// Copies the top of Dota's window as it is on the screen, the way a screenshot tool does. It asks
// Windows for the picture and does nothing to the game or its process. Elsewhere there is none.
#include <stddef.h>
#include <stdint.h>

#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#ifndef UNICODE
#define UNICODE
#endif
#include <windows.h>
#include <shellscalingapi.h>
#include <string.h>

// The part of the window that is copied, in 1080ths of its height, and the height it is shrunk to.
enum { STRIP = 110, TALL = 1080 };

typedef struct { HWND window; int rank; } Search;

// Dota's window has this title. A folder or a store page can have it too, but not this class.
static BOOL CALLBACK look_for_dota(HWND at, LPARAM found) {
    Search *search = (Search *)found;
    WCHAR title[64], class[64];
    if (!IsWindowVisible(at) || IsIconic(at) || !GetWindowTextW(at, title, 64) || lstrcmpiW(title, L"Dota 2")) return TRUE;
    if (!GetClassNameW(at, class, 64)) return TRUE;
    int rank = !lstrcmpW(class, L"SDL_app") || !lstrcmpW(class, L"Valve001") ? 2 : 1;
    if (rank > search->rank) { search->window = at; search->rank = rank; }
    return TRUE;
}

// Where the inside of Dota's window is on the screen.
static HWND find_dota(RECT *place) {
    Search search = { NULL, 0 };
    EnumWindows(look_for_dota, (LPARAM)&search);
    POINT corner = { 0, 0 };
    if (!search.window || !GetClientRect(search.window, place) || !ClientToScreen(search.window, &corner)) return NULL;
    OffsetRect(place, corner.x, corner.y);
    return place->right - place->left >= 640 && place->bottom - place->top >= 480 ? search.window : NULL;
}

// Whether at least half of the strip shows Dota. Overlays that let clicks through do not count.
static int in_view(HWND dota, const RECT *place, int high) {
    int seen = 0;
    for (int i = 0; i < 10; i++) {
        POINT at = { place->left + (place->right - place->left) * (2 * i + 1) / 20, place->top + high / 3 };
        HWND there = WindowFromPoint(at);
        if (there && GetAncestor(there, GA_ROOT) == dota) seen++;
    }
    return seen >= 5;
}

// Fills `out` with the strip, 4 bytes for each point: blue, green, red and one without a meaning.
// Returns its width, its height and the height of the whole window, 16 bits each from the lowest,
// or 0 when Dota is not on the screen.
int64_t dota_pt_screen_copy(uint8_t *out, size_t len) {
    RECT place;
    HWND dota = find_dota(&place);
    if (!dota) return 0;
    int wide = place.right - place.left, full = place.bottom - place.top, strip = full * STRIP / 1080;
    if (!in_view(dota, &place, strip)) return 0;
    int tall = full > TALL ? TALL : full;
    int w = MulDiv(wide, tall, full), h = tall * STRIP / 1080;
    if (w <= 0 || w > 0xffff || h <= 0 || (size_t)w * (size_t)h * 4 > len) return 0;
    BITMAPINFO info;
    memset(&info, 0, sizeof info);
    info.bmiHeader.biSize = sizeof info.bmiHeader;
    info.bmiHeader.biWidth = w;
    info.bmiHeader.biHeight = -h;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    info.bmiHeader.biCompression = BI_RGB;
    int64_t result = 0;
    void *bits = NULL;
    HDC screen = GetDC(NULL), copy = screen ? CreateCompatibleDC(screen) : NULL;
    HBITMAP picture = copy ? CreateDIBSection(copy, &info, DIB_RGB_COLORS, &bits, NULL, 0) : NULL;
    if (picture && bits) {
        HGDIOBJ before = SelectObject(copy, picture);
        // Averages the points when the picture gets smaller.
        SetStretchBltMode(copy, HALFTONE);
        SetBrushOrgEx(copy, 0, 0, NULL);
        BOOL done = tall == full ? BitBlt(copy, 0, 0, w, h, screen, place.left, place.top, SRCCOPY) : StretchBlt(copy, 0, 0, w, h, screen, place.left, place.top, wide, strip, SRCCOPY);
        GdiFlush();
        if (done) {
            memcpy(out, bits, (size_t)w * (size_t)h * 4);
            result = (int64_t)w | (int64_t)h << 16 | (int64_t)tall << 32;
        }
        SelectObject(copy, before);
    }
    if (picture) DeleteObject(picture);
    if (copy) DeleteDC(copy);
    if (screen) ReleaseDC(NULL, screen);
    return result;
}

// Turns a point into the units the overlays are placed with: each display starts at its real corner
// and counts in its own scale from there. Returns the display's DPI, or 0.
static int counted(HMONITOR on, POINT at, int32_t *out) {
    MONITORINFO display;
    memset(&display, 0, sizeof display);
    display.cbSize = sizeof display;
    if (!on || !GetMonitorInfoW(on, &display)) return 0;
    UINT x = 96, y = 96;
    if (FAILED(GetDpiForMonitor(on, MDT_EFFECTIVE_DPI, &x, &y)) || !x) x = 96;
    out[0] = display.rcMonitor.left + MulDiv(at.x - display.rcMonitor.left, 96, (int)x);
    out[1] = display.rcMonitor.top + MulDiv(at.y - display.rcMonitor.top, 96, (int)x);
    return (int)x;
}

// Where Dota's window is: left, top, width and height.
int32_t dota_pt_screen_place(int32_t *out, size_t count) {
    RECT place;
    HWND dota = count >= 4 ? find_dota(&place) : NULL;
    if (!dota) return 0;
    int dpi = counted(MonitorFromWindow(dota, MONITOR_DEFAULTTONEAREST), (POINT){ place.left, place.top }, out);
    if (!dpi) return 0;
    out[2] = MulDiv(place.right - place.left, 96, dpi);
    out[3] = MulDiv(place.bottom - place.top, 96, dpi);
    return 1;
}

// Where the mouse is.
int32_t dota_pt_screen_mouse(int32_t *out, size_t count) {
    POINT at;
    return count >= 2 && GetCursorPos(&at) && counted(MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST), at, out);
}

static BOOL CALLBACK look_for_overlay(HWND at, LPARAM found) {
    DWORD process = 0;
    WCHAR title[32];
    GetWindowThreadProcessId(at, &process);
    if (process != GetCurrentProcessId() || !GetWindowTextW(at, title, 32) || lstrcmpW(title, L"dota-pt overlay")) return TRUE;
    *(HWND *)found = at;
    return FALSE;
}

static HWND find_overlay(void) {
    HWND overlay = NULL;
    EnumWindows(look_for_overlay, (LPARAM)&overlay);
    return overlay;
}

// Makes the overlay take clicks or let them through. Either way Dota stays the active window.
void dota_pt_screen_clicks(int32_t on) {
    HWND overlay = find_overlay();
    if (!overlay) return;
    // The two styles with which Blood opens a window that lets clicks through.
    const LONG_PTR through = WS_EX_LAYERED | WS_EX_TRANSPARENT;
    LONG_PTR style = GetWindowLongPtrW(overlay, GWL_EXSTYLE);
    SetWindowLongPtrW(overlay, GWL_EXSTYLE, on ? style & ~through : style | through);
    // Without DirectComposition, Windows shows such a window only after this.
    if (!on && !(style & WS_EX_NOREDIRECTIONBITMAP)) SetLayeredWindowAttributes(overlay, 0, 255, LWA_ALPHA);
}

// Gives the keyboard to the overlay, which Windows allows right after a click on it, or back to
// Dota when the overlay has it. Returns whether the overlay has it now.
int32_t dota_pt_screen_keys(int32_t on) {
    HWND overlay = find_overlay(), front = GetForegroundWindow();
    if (!overlay) return 0;
    if (on && front != overlay) SetForegroundWindow(overlay);
    if (!on && front == overlay) {
        RECT place;
        HWND dota = find_dota(&place);
        if (dota) SetForegroundWindow(dota);
    }
    return GetForegroundWindow() == overlay;
}

// Which window the player is in: 2 for the overlay, 1 for another one of this app, or 0.
int32_t dota_pt_screen_ours(void) {
    DWORD process = 0;
    HWND front = GetForegroundWindow();
    if (front) GetWindowThreadProcessId(front, &process);
    if (process != GetCurrentProcessId()) return 0;
    return front == find_overlay() ? 2 : 1;
}
#else
int64_t dota_pt_screen_copy(uint8_t *out, size_t len) { (void)out; (void)len; return 0; }
int32_t dota_pt_screen_place(int32_t *out, size_t count) { (void)out; (void)count; return 0; }
int32_t dota_pt_screen_mouse(int32_t *out, size_t count) { (void)out; (void)count; return 0; }
int32_t dota_pt_screen_ours(void) { return 0; }
int32_t dota_pt_screen_keys(int32_t on) { (void)on; return 0; }
void dota_pt_screen_clicks(int32_t on) { (void)on; }
#endif

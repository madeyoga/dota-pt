// The icon next to the Windows clock. It runs on its own thread, so an open menu never holds up the
// overlay. The app asks for the last choice with dota_pt_tray_poll. Elsewhere there is no icon.
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

// The same numbers as in tray.blood.
enum { NOTHING, OPEN_WINDOW, OPEN_REVIEW, OPEN_HEROES, OPEN_SETTINGS, TOGGLE_OVERLAY, QUIT, OPEN_ANY };

#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#ifndef UNICODE
#define UNICODE
#endif
#include <windows.h>
#include <shellapi.h>
#include <string.h>

#define WM_ICON (WM_APP + 1)
#define WM_NEW_TIP (WM_APP + 2)
#define WM_RAISE (WM_APP + 3)

static volatile LONG chosen, overlay_shown = 1;
static HWND window;
static HANDLE thread, ready;
static HICON icon;
static UINT taskbar_created;
static SRWLOCK tip_lock = SRWLOCK_INIT;
// Held by calls that use `window` and `thread`, so that any thread may make them.
static SRWLOCK calls = SRWLOCK_INIT;
static WCHAR tip[128] = L"dota-pt";

static void choose(LONG what) { InterlockedExchange(&chosen, what); }

// A clock face in the overlay's amber, drawn here so that the app stays one file.
static HICON draw_icon(int size) {
    BITMAPINFO info;
    memset(&info, 0, sizeof info);
    info.bmiHeader.biSize = sizeof info.bmiHeader;
    info.bmiHeader.biWidth = size;
    info.bmiHeader.biHeight = -size;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    info.bmiHeader.biCompression = BI_RGB;
    void *bits = NULL;
    HBITMAP color = CreateDIBSection(NULL, &info, DIB_RGB_COLORS, &bits, NULL, 0);
    HBITMAP mask = CreateBitmap(size, size, 1, 1, NULL);
    HICON made = NULL;
    if (color && mask && bits) {
        uint32_t *pixels = bits;
        // Each pixel is the average of 4 x 4 points, for smooth edges. Lengths are parts of the size.
        for (int y = 0; y < size; y++) {
            for (int x = 0; x < size; x++) {
                int face = 0, hand = 0;
                for (int i = 0; i < 16; i++) {
                    float px = ((float)x + ((float)(i % 4) + 0.5f) / 4.0f) / (float)size - 0.5f;
                    float py = ((float)y + ((float)(i / 4) + 0.5f) / 4.0f) / (float)size - 0.5f;
                    if (px * px + py * py > 0.23f) continue;
                    int up = px > -0.055f && px < 0.055f && py > -0.33f && py < 0.055f;
                    int right = py > -0.055f && py < 0.055f && px > -0.055f && px < 0.25f;
                    if (up || right) hand++; else face++;
                }
                uint32_t a = (uint32_t)(face + hand) * 255u / 16u;
                uint32_t r = (uint32_t)(face * 0xff + hand * 0x14) / 16u;
                uint32_t g = (uint32_t)(face * 0xc8 + hand * 0x18) / 16u;
                uint32_t b = (uint32_t)(face * 0x57 + hand * 0x1f) / 16u;
                pixels[y * size + x] = a << 24 | r << 16 | g << 8 | b;
            }
        }
        ICONINFO parts = { TRUE, 0, 0, mask, color };
        made = CreateIconIndirect(&parts);
    }
    if (color) DeleteObject(color);
    if (mask) DeleteObject(mask);
    return made;
}

static BOOL show_icon(DWORD how) {
    NOTIFYICONDATAW data;
    memset(&data, 0, sizeof data);
    data.cbSize = sizeof data;
    data.hWnd = window;
    data.uID = 1;
    data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.uCallbackMessage = WM_ICON;
    data.hIcon = icon;
    AcquireSRWLockShared(&tip_lock);
    memcpy(data.szTip, tip, sizeof tip);
    ReleaseSRWLockShared(&tip_lock);
    return Shell_NotifyIconW(how, &data);
}

static void show_menu(void) {
    HMENU menu = CreatePopupMenu();
    if (!menu) return;
    AppendMenuW(menu, MF_STRING, OPEN_WINDOW, L"Match history");
    AppendMenuW(menu, MF_STRING, OPEN_REVIEW, L"Match review");
    AppendMenuW(menu, MF_STRING, OPEN_HEROES, L"Compare heroes");
    AppendMenuW(menu, MF_STRING, OPEN_SETTINGS, L"Settings");
    AppendMenuW(menu, MF_SEPARATOR, 0, NULL);
    AppendMenuW(menu, MF_STRING | (overlay_shown ? MF_CHECKED : 0u), TOGGLE_OVERLAY, L"Show match overlay");
    AppendMenuW(menu, MF_SEPARATOR, 0, NULL);
    AppendMenuW(menu, MF_STRING, QUIT, L"Quit");
    SetMenuDefaultItem(menu, OPEN_WINDOW, FALSE);
    POINT at;
    GetCursorPos(&at);
    // Without these two calls around it, the menu would stay open after a click elsewhere.
    SetForegroundWindow(window);
    LONG what = (LONG)TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY, at.x, at.y, 0, window, NULL);
    PostMessageW(window, WM_NULL, 0, 0);
    DestroyMenu(menu);
    if (what) choose(what);
}

// Brings the app's window to the front if `at` is that window. The overlay has another title.
static BOOL CALLBACK raise_ours(HWND at, LPARAM unused) {
    (void)unused;
    DWORD process = 0;
    WCHAR title[32];
    GetWindowThreadProcessId(at, &process);
    if (process != GetCurrentProcessId() || !IsWindowVisible(at) || !GetWindowTextW(at, title, 32) || lstrcmpW(title, L"dota-pt")) return TRUE;
    if (IsIconic(at)) ShowWindowAsync(at, SW_RESTORE);
    SetForegroundWindow(at);
    return FALSE;
}

static LRESULT CALLBACK on_message(HWND at, UINT message, WPARAM w, LPARAM l) {
    if (message == WM_ICON) {
        if (l == WM_LBUTTONDBLCLK) choose(OPEN_ANY);
        if (l == WM_RBUTTONUP) show_menu();
        return 0;
    }
    if (message == WM_NEW_TIP) { show_icon(NIM_MODIFY); return 0; }
    if (message == WM_RAISE) { EnumWindows(raise_ours, 0); return 0; }
    // Windows Explorer restarted and lost its icons.
    if (message == taskbar_created && taskbar_created) { show_icon(NIM_ADD); return 0; }
    if (message == WM_CLOSE) { DestroyWindow(at); return 0; }
    if (message == WM_DESTROY) { show_icon(NIM_DELETE); PostQuitMessage(0); return 0; }
    return DefWindowProcW(at, message, w, l);
}

static DWORD WINAPI run(void *unused) {
    (void)unused;
    WNDCLASSEXW kind;
    memset(&kind, 0, sizeof kind);
    kind.cbSize = sizeof kind;
    kind.lpfnWndProc = on_message;
    kind.hInstance = GetModuleHandleW(NULL);
    kind.lpszClassName = L"dota-pt tray";
    RegisterClassExW(&kind);
    taskbar_created = RegisterWindowMessageW(L"TaskbarCreated");
    icon = draw_icon(GetSystemMetrics(SM_CXSMICON) >= 16 ? GetSystemMetrics(SM_CXSMICON) : 16);
    // A hidden window of its own, not a message-only one, which would miss TaskbarCreated.
    window = CreateWindowExW(WS_EX_TOOLWINDOW, kind.lpszClassName, L"dota-pt", WS_POPUP, 0, 0, 0, 0, NULL, NULL, kind.hInstance, NULL);
    BOOL shown = window && show_icon(NIM_ADD);
    if (window && !shown) { DestroyWindow(window); window = NULL; }
    SetEvent(ready);
    if (!shown) return 1;
    MSG message;
    while (GetMessageW(&message, NULL, 0, 0) > 0) { TranslateMessage(&message); DispatchMessageW(&message); }
    if (icon) DestroyIcon(icon);
    return 0;
}

// Whether the icon is there now.
static int32_t open_tray(void) {
    if (thread) return 1;
    ready = CreateEventW(NULL, TRUE, FALSE, NULL);
    if (!ready) return 0;
    thread = CreateThread(NULL, 0, run, NULL, 0, NULL);
    if (thread) WaitForSingleObject(ready, 5000);
    CloseHandle(ready);
    if (thread && window) return 1;
    if (thread) { CloseHandle(thread); thread = NULL; }
    return 0;
}

int32_t dota_pt_tray_open(void) {
    AcquireSRWLockExclusive(&calls);
    int32_t opened = open_tray();
    ReleaseSRWLockExclusive(&calls);
    return opened;
}

// What was chosen since the last call.
int32_t dota_pt_tray_poll(void) { return (int32_t)InterlockedExchange(&chosen, NOTHING); }

void dota_pt_tray_overlay(int32_t shown) { InterlockedExchange(&overlay_shown, shown); }

// The text under the pointer, in UTF-8.
void dota_pt_tray_tip(const uint8_t *text, size_t len) {
    WCHAR wide[128];
    int n = len > 0 && len < 128 ? MultiByteToWideChar(CP_UTF8, 0, (const char *)text, (int)len, wide, 127) : 0;
    if (n <= 0) return;
    wide[n] = 0;
    AcquireSRWLockExclusive(&tip_lock);
    memcpy(tip, wide, sizeof(WCHAR) * (size_t)(n + 1));
    ReleaseSRWLockExclusive(&tip_lock);
    AcquireSRWLockExclusive(&calls);
    if (window) PostMessageW(window, WM_NEW_TIP, 0, 0);
    ReleaseSRWLockExclusive(&calls);
}

// Brings the open window to the front.
void dota_pt_tray_raise(void) {
    AcquireSRWLockExclusive(&calls);
    if (window) PostMessageW(window, WM_RAISE, 0, 0);
    ReleaseSRWLockExclusive(&calls);
}

// Lets the dota-pt that already runs come to the front. Windows allows that only to the program the
// player just started, which can pass it on.
void dota_pt_tray_yield(void) { AllowSetForegroundWindow(ASFW_ANY); }

// Shows why the app cannot start, in UTF-8, and waits for OK.
void dota_pt_tray_alert(const uint8_t *text, size_t len) {
    WCHAR wide[1024];
    int n = MultiByteToWideChar(CP_UTF8, 0, (const char *)text, (int)(len < 1023 ? len : 1023), wide, 1023);
    wide[n > 0 ? n : 0] = 0;
    MessageBoxW(NULL, wide, L"dota-pt", MB_OK | MB_ICONERROR | MB_SETFOREGROUND);
}

void dota_pt_tray_close(void) {
    AcquireSRWLockExclusive(&calls);
    if (thread) {
        PostMessageW(window, WM_CLOSE, 0, 0);
        WaitForSingleObject(thread, 2000);
        CloseHandle(thread);
        thread = NULL;
        window = NULL;
    }
    ReleaseSRWLockExclusive(&calls);
}
#else
int32_t dota_pt_tray_open(void) { return 0; }
int32_t dota_pt_tray_poll(void) { return NOTHING; }
void dota_pt_tray_overlay(int32_t shown) { (void)shown; }
void dota_pt_tray_tip(const uint8_t *text, size_t len) { (void)text; (void)len; }
void dota_pt_tray_raise(void) {}
void dota_pt_tray_yield(void) {}
void dota_pt_tray_alert(const uint8_t *text, size_t len) { fprintf(stderr, "%.*s\n", (int)len, (const char *)text); }
void dota_pt_tray_close(void) {}
#endif

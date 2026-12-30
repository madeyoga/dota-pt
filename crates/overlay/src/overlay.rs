//! The on-screen part: a small transparent window that stays above the game,
//! lets every click through and never takes focus.

use std::{
    cell::RefCell,
    rc::Rc,
    sync::PoisonError,
    time::{Duration, Instant},
};

use anyhow::{Context as _, Result};
use dota_pt_core::{config::OverlayConfig, listener::SharedState, state::Status};
use gpui::{
    AsyncApp, Bounds, Context, Render, Window, WindowBackgroundAppearance, WindowBounds,
    WindowKind, WindowOptions, div, point, prelude::*, px, rgb, rgba, size,
};

const REFRESH: Duration = Duration::from_millis(100);

struct Overlay {
    status: Status,
}

impl Overlay {
    fn new(state: SharedState, cx: &mut Context<Self>) -> Self {
        cx.spawn(async move |this, cx| {
            loop {
                let status =
                    state.lock().unwrap_or_else(PoisonError::into_inner).status(Instant::now());
                let updated = this.update(cx, |this, cx| {
                    if this.status != status {
                        this.status = status;
                        cx.notify();
                    }
                });
                if updated.is_err() {
                    break;
                }
                cx.background_executor().timer(REFRESH).await;
            }
        })
        .detach();
        Self { status: Status::NoData }
    }
}

impl Render for Overlay {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (text, color) = match self.status {
            Status::Playing(clock) if clock.paused => (clock.to_string(), rgb(0x9aa4b2)),
            Status::Playing(clock) => (clock.to_string(), rgb(0xffffff)),
            Status::NoMatch => ("--:--".to_owned(), rgb(0x9aa4b2)),
            Status::NoData => ("no data".to_owned(), rgb(0x9aa4b2)),
        };
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .rounded_lg()
            .bg(rgba(0x0b0f14b0))
            .text_size(px(24.))
            .text_color(color)
            .child(text)
    }
}

/// Shows the overlay and blocks until it closes.
pub fn run(config: OverlayConfig, state: SharedState) -> Result<()> {
    let outcome = Rc::new(RefCell::new(Ok(())));
    let result = outcome.clone();
    gpui_platform::application().run(move |cx| {
        cx.spawn(async move |cx| {
            if let Err(error) = open(&config, state, cx).await {
                *result.borrow_mut() = Err(error);
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
    outcome.replace(Ok(()))
}

async fn open(config: &OverlayConfig, state: SharedState, cx: &mut AsyncApp) -> Result<()> {
    let bounds = Bounds::new(point(px(config.x), px(config.y)), size(px(112.), px(44.)));
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: None,
        focus: false,
        show: true,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        window_background: WindowBackgroundAppearance::Transparent,
        app_id: Some("dota-pt".into()),
        kind: window_kind(config),
        ..Default::default()
    };
    // Applied while the window is being built, before it can catch a click.
    let input_ignored = Rc::new(RefCell::new(Ok(())));
    let result = input_ignored.clone();
    cx.open_window(options, move |window, cx| {
        *result.borrow_mut() = ignore_input(window);
        cx.new(|cx| Overlay::new(state, cx))
    })
    .await
    .context("could not open the overlay window")?;
    input_ignored.replace(Ok(()))
}

#[cfg(not(target_os = "linux"))]
fn window_kind(_: &OverlayConfig) -> WindowKind {
    WindowKind::PopUp
}

/// Wayland has no "always on top" for normal windows; layer-shell is the
/// protocol for overlays. It ignores window bounds, so position is a margin.
#[cfg(target_os = "linux")]
fn window_kind(config: &OverlayConfig) -> WindowKind {
    use gpui::layer_shell::{Anchor, KeyboardInteractivity, Layer, LayerShellOptions};
    WindowKind::LayerShell(LayerShellOptions {
        namespace: "dota-pt".into(),
        layer: Layer::Overlay,
        anchor: Anchor::TOP | Anchor::LEFT,
        margin: Some((px(config.y), px(0.), px(0.), px(config.x))),
        keyboard_interactivity: KeyboardInteractivity::None,
        ..Default::default()
    })
}

#[cfg(target_os = "linux")]
fn ignore_input(window: &mut Window) -> Result<()> {
    window.set_input_region(Some(&[]));
    Ok(())
}

/// GPUI has no click-through setting on Windows, so set the window styles.
#[cfg(windows)]
fn ignore_input(window: &mut Window) -> Result<()> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::{
        Foundation::{COLORREF, HWND},
        UI::WindowsAndMessaging::{
            GWL_EXSTYLE, GetWindowLongPtrW, HWND_TOPMOST, LWA_ALPHA, SWP_FRAMECHANGED,
            SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetLayeredWindowAttributes, SetWindowLongPtrW,
            SetWindowPos, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP,
            WS_EX_TRANSPARENT,
        },
    };

    let RawWindowHandle::Win32(handle) = HasWindowHandle::window_handle(window)
        .map_err(|error| anyhow::anyhow!("no window handle: {error}"))?
        .as_raw()
    else {
        anyhow::bail!("the overlay is not a Win32 window");
    };
    let hwnd = HWND(handle.hwnd.get() as *mut _);
    // Windows passes clicks to other programs only when a window is both
    // layered and transparent; either style alone is not enough.
    let wanted = (WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE).0 as isize;
    // SAFETY: `hwnd` is this process's open window, used on the thread that owns it.
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | wanted);
        // Without DirectComposition a layered window stays invisible until its
        // opacity is set.
        if style & WS_EX_NOREDIRECTIONBITMAP.0 as isize == 0 {
            SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA)?;
        }
        SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        )?;
        anyhow::ensure!(
            GetWindowLongPtrW(hwnd, GWL_EXSTYLE) & wanted == wanted,
            "Windows refused the click-through styles"
        );
    }
    Ok(())
}

#[cfg(not(any(target_os = "linux", windows)))]
compile_error!("the overlay supports Windows and Linux (Wayland) only");

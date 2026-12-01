//! Custom tray popup: a small borderless window opened above the tray icon,
//! rendered by the React frontend (`index.html?view=tray`).

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{
    AppHandle, LogicalSize, Manager, PhysicalPosition, Rect, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

pub const POPUP_LABEL: &str = "tray-popup";
const POPUP_WIDTH: f64 = 400.0;
const POPUP_INITIAL_HEIGHT: f64 = 320.0;
const MARGIN: f64 = 8.0;

/// Time the popup was last hidden by losing focus. A tray click that arrives
/// right after is the click that caused the blur, so it must not reopen it.
static LAST_BLUR_HIDE_MS: AtomicU64 = AtomicU64::new(0);

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Creates the hidden popup window once, so the first click opens instantly.
pub fn ensure_popup(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    if let Some(window) = app.get_webview_window(POPUP_LABEL) {
        return Ok(window);
    }
    WebviewWindowBuilder::new(app, POPUP_LABEL, WebviewUrl::App("index.html?view=tray".into()))
        .title("Claude Launcher")
        .inner_size(POPUP_WIDTH, POPUP_INITIAL_HEIGHT)
        .decorations(false)
        .resizable(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .transparent(true)
        .shadow(false)
        .visible(false)
        .build()
}

/// Opens the popup above the tray icon, or hides it when already open.
pub fn toggle_popup(app: &AppHandle, click: PhysicalPosition<f64>, icon: Rect) {
    if now_ms().saturating_sub(LAST_BLUR_HIDE_MS.load(Ordering::Relaxed)) < 300 {
        return;
    }
    let Ok(window) = ensure_popup(app) else {
        return;
    };
    if window.is_visible().unwrap_or(false) {
        let _ = window.hide();
        return;
    }

    let monitor = app.monitor_from_point(click.x, click.y).ok().flatten();
    let scale = monitor.as_ref().map(|m| m.scale_factor()).unwrap_or(1.0);
    let size = window
        .outer_size()
        .map(|s| (s.width as f64, s.height as f64))
        .unwrap_or((POPUP_WIDTH * scale, POPUP_INITIAL_HEIGHT * scale));
    let icon_pos = icon.position.to_physical::<f64>(scale);
    let icon_size = icon.size.to_physical::<f64>(scale);

    let (x, y) = match monitor {
        Some(m) => {
            let work = m.work_area();
            let (wx, wy) = (work.position.x as f64, work.position.y as f64);
            let (ww, wh) = (work.size.width as f64, work.size.height as f64);
            let margin = MARGIN * scale;
            let centered = icon_pos.x + icon_size.width / 2.0 - size.0 / 2.0;
            let x = centered.clamp(wx + margin, (wx + ww - size.0 - margin).max(wx + margin));
            // Taskbar at the bottom (usual case): open above it, else below a top taskbar.
            let y = if icon_pos.y >= wy + wh / 2.0 {
                wy + wh - size.1 - margin
            } else {
                wy + margin
            };
            (x, y)
        }
        None => (click.x - size.0 / 2.0, click.y - size.1 - MARGIN),
    };

    let _ = window.set_position(PhysicalPosition::new(x.round() as i32, y.round() as i32));
    let _ = window.show();
    let _ = window.set_focus();
}

/// Hides the popup (used on focus loss and from the frontend).
pub fn hide_popup(app: &AppHandle, from_blur: bool) {
    if let Some(window) = app.get_webview_window(POPUP_LABEL) {
        if from_blur {
            LAST_BLUR_HIDE_MS.store(now_ms(), Ordering::Relaxed);
        }
        let _ = window.hide();
    }
}

/// Resizes the popup to fit its content. The edge next to the tray stays in
/// place: the bottom edge above a bottom taskbar, the top edge under a top
/// bar (macOS menu bar).
pub fn resize_popup(app: &AppHandle, height: f64) -> Result<(), String> {
    let window = app
        .get_webview_window(POPUP_LABEL)
        .ok_or_else(|| "Popup introuvable.".to_string())?;
    let height = height.clamp(120.0, 640.0);
    let before_pos = window.outer_position().map_err(|e| e.to_string())?;
    let before_size = window.outer_size().map_err(|e| e.to_string())?;
    let visible = window.is_visible().unwrap_or(false);

    window
        .set_size(LogicalSize::new(POPUP_WIDTH, height))
        .map_err(|e| e.to_string())?;

    if visible {
        let after_size = window.outer_size().map_err(|e| e.to_string())?;
        let anchored_top = window
            .current_monitor()
            .ok()
            .flatten()
            .map(|m| {
                let work = m.work_area();
                let mid = work.position.y + work.size.height as i32 / 2;
                before_pos.y + before_size.height as i32 / 2 < mid
            })
            .unwrap_or(cfg!(target_os = "macos"));
        if !anchored_top {
            let bottom = before_pos.y + before_size.height as i32;
            let _ = window.set_position(PhysicalPosition::new(
                before_pos.x,
                bottom - after_size.height as i32,
            ));
        }
    }
    Ok(())
}

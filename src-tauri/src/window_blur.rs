//! Backdrop of the transparent main window: adjustable blur on macOS,
//! rounded corners only on Windows (see `round_corners` below).
//!
//! The public vibrancy materials (NSVisualEffectView) all use a fixed, strong
//! blur. The window server can blur a window's backdrop with any radius
//! through `CGSSetWindowBackgroundBlurRadius`, the call terminal apps use for
//! their blur slider. It is private API, which the app already opts into
//! (`macOSPrivateApi`). Failures are ignored: the window then stays plainly
//! transparent.

#[cfg(target_os = "macos")]
pub fn apply(window: &tauri::WebviewWindow, radius: i32) {
    use objc2::msg_send;
    use objc2::runtime::AnyObject;

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGSDefaultConnectionForThread() -> i32;
        fn CGSSetWindowBackgroundBlurRadius(connection: i32, window: u32, radius: i32) -> i32;
    }

    let Ok(ns_window) = window.ns_window() else {
        return;
    };
    if ns_window.is_null() {
        return;
    }
    // SAFETY: `ns_window` is the live NSWindow owned by this Tauri window, and
    // this runs on the main thread (app setup), as AppKit requires.
    unsafe {
        let ns_window = &*(ns_window as *const AnyObject);
        let number: isize = msg_send![ns_window, windowNumber];
        if number > 0 {
            CGSSetWindowBackgroundBlurRadius(CGSDefaultConnectionForThread(), number as u32, radius);
        }
    }
}

/// Windows has no usable blur behind the window: the Gaussian "blur behind"
/// flickers while the window is dragged, and the acrylic and Mica materials
/// paint an opaque tint that hides the opacity setting. The window stays
/// plainly transparent, and only asks DWM for rounded corners (Windows 11),
/// so its outline and shadow follow the rounded shell. Failures are ignored
/// (Windows 10 keeps square corners).
#[cfg(windows)]
pub fn round_corners(window: &tauri::WebviewWindow) {
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    };

    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    let corners = DWMWCP_ROUND;
    // SAFETY: the handle is the live window owned by this Tauri window and
    // `corners` outlives the call.
    unsafe {
        DwmSetWindowAttribute(
            hwnd.0 as windows_sys::Win32::Foundation::HWND,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            (&corners as *const i32).cast(),
            std::mem::size_of::<i32>() as u32,
        );
    }
}

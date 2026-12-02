//! Light, adjustable blur behind the transparent main window on macOS.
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

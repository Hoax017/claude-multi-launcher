import { invoke } from "@tauri-apps/api/core";
import { isWindows } from "./platform";

/** Defaults, mirrored from `DEFAULT_WINDOW_BLUR` / `DEFAULT_WINDOW_OPACITY` in Rust. */
export const DEFAULT_WINDOW_BLUR = 30;
export const DEFAULT_WINDOW_OPACITY = isWindows ? 90 : 52;

/**
 * Applies the main window backdrop: background opacity through a CSS
 * variable, and the desktop blur radius through the native window (macOS).
 */
export function applyAppearance(blur: number, opacity: number) {
  document.documentElement.style.setProperty("--shell-alpha", String(opacity / 100));
  void invoke("set_window_blur", { radius: blur }).catch(() => {});
}

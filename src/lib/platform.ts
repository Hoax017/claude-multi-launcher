/** True when the launcher runs on macOS (WKWebView reports "Macintosh"). */
export const isMac =
  typeof navigator !== "undefined" && /Mac/i.test(navigator.userAgent);

/** True when the launcher runs on Windows (WebView2 reports "Windows"). */
export const isWindows =
  typeof navigator !== "undefined" && /Windows/i.test(navigator.userAgent);

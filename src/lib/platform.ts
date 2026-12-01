/** True when the launcher runs on macOS (WKWebView reports "Macintosh"). */
export const isMac =
  typeof navigator !== "undefined" && /Mac/i.test(navigator.userAgent);

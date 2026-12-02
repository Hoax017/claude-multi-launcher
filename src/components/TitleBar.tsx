import { getCurrentWindow } from "@tauri-apps/api/window";
import { useT } from "../i18n";
import { isMac } from "../lib/platform";

/**
 * Custom title bar for the undecorated main window: a drag region plus
 * window controls laid out like the host OS (traffic lights on the left on
 * macOS, icon buttons on the right elsewhere). Closing hides the window to
 * the tray, as the native close button did.
 */
export function TitleBar() {
  const t = useT();
  // Resolved on click, so rendering never depends on the Tauri runtime.
  const close = () => void getCurrentWindow().close();
  const minimize = () => void getCurrentWindow().minimize();
  const maximize = () => void getCurrentWindow().toggleMaximize();

  return (
    <div
      data-tauri-drag-region
      className="titlebar sticky top-0 z-40 flex h-10 shrink-0 items-center px-3.5 select-none"
    >
      {isMac ? (
        <div className="group flex items-center gap-2" dir="ltr">
          <button type="button" aria-label={t("common.close")} data-tip={t("common.close")} onClick={close} className="traffic bg-[#ff5f57]">
            <svg viewBox="0 0 10 10"><path d="M3 3l4 4M7 3l-4 4" /></svg>
          </button>
          <button type="button" aria-label={t("window.minimize")} data-tip={t("window.minimize")} onClick={minimize} className="traffic bg-[#febc2e]">
            <svg viewBox="0 0 10 10"><path d="M2.5 5h5" /></svg>
          </button>
          <button type="button" aria-label={t("window.maximize")} data-tip={t("window.maximize")} onClick={maximize} className="traffic bg-[#28c840]">
            <svg viewBox="0 0 10 10"><path d="M3 3h4v4H3z" /></svg>
          </button>
        </div>
      ) : (
        <div className="ms-auto flex items-center gap-0.5" dir="ltr">
          <button type="button" aria-label={t("window.minimize")} data-tip={t("window.minimize")} onClick={minimize} className="win-ctl">
            <svg viewBox="0 0 12 12"><path d="M2 6h8" /></svg>
          </button>
          <button type="button" aria-label={t("window.maximize")} data-tip={t("window.maximize")} onClick={maximize} className="win-ctl">
            <svg viewBox="0 0 12 12"><rect x="2.5" y="2.5" width="7" height="7" rx="1" /></svg>
          </button>
          <button type="button" aria-label={t("common.close")} data-tip={t("common.close")} onClick={close} className="win-ctl win-ctl-close">
            <svg viewBox="0 0 12 12"><path d="M3 3l6 6M9 3l-6 6" /></svg>
          </button>
        </div>
      )}
    </div>
  );
}

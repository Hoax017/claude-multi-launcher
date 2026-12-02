import { useEffect, useRef, useState } from "react";
import { folderName } from "./CliLaunchModal";
import { useT } from "../i18n";

export interface LaunchSplitButtonProps {
  /** Main button label ("Lancer" or "Afficher"). */
  label: string;
  /** Main button look: primary (launch) or neutral (focus). */
  variant?: "primary" | "neutral";
  disabled?: boolean;
  size?: "sm" | "md";
  /** Show the Desktop launch entry in the menu (hidden when already running). */
  showDesktopEntry?: boolean;
  /** Open the menu above the button (small windows such as the tray popup). */
  placement?: "down" | "up";
  onMain: () => void;
  /** Launch the CLI in `dir`, or in the home folder when null. */
  onLaunchCli: (dir: string | null) => void;
  /** Open the folder chooser for a CLI launch. */
  onPickCliFolder: () => void;
  /** Folders the CLI was recently opened in, most recent first. */
  recentDirs?: string[];
  /** Max number of recent folders listed in the menu. */
  maxRecent?: number;
  onOpenChange?: (open: boolean) => void;
}


const VARIANTS = {
  primary: {
    main: "bg-[#D97757] text-white hover:bg-[#c56748] font-semibold",
    divider: "border-l border-white/25",
  },
  neutral: {
    main: "bg-neutral-800 text-neutral-100 hover:bg-neutral-700 font-medium",
    divider: "border-l border-neutral-600/70",
  },
};

/** Main action button with a chevron that opens a small menu (Desktop / CLI). */
export function LaunchSplitButton({
  label,
  variant = "primary",
  disabled = false,
  size = "md",
  showDesktopEntry = false,
  placement = "down",
  onMain,
  onLaunchCli,
  onPickCliFolder,
  recentDirs = [],
  maxRecent = 6,
  onOpenChange,
}: LaunchSplitButtonProps) {
  const t = useT();
  const [open, setOpenState] = useState(false);
  const setOpen = (next: boolean | ((v: boolean) => boolean)) => {
    setOpenState((prev) => {
      const value = typeof next === "function" ? next(prev) : next;
      if (value !== prev) onOpenChange?.(value);
      return value;
    });
  };
  const rootRef = useRef<HTMLDivElement>(null);
  const styles = VARIANTS[variant];
  const pad = size === "sm" ? "py-1 text-[11px]" : "py-1.5 text-xs";

  useEffect(() => {
    if (!open) return;
    const onPointer = (e: PointerEvent) => {
      if (!rootRef.current?.contains(e.target as Node)) setOpen(false);
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.stopPropagation();
        setOpen(false);
      }
    };
    document.addEventListener("pointerdown", onPointer);
    document.addEventListener("keydown", onKey, true);
    return () => {
      document.removeEventListener("pointerdown", onPointer);
      document.removeEventListener("keydown", onKey, true);
    };
  }, [open]);

  const pick = (action: () => void) => {
    setOpen(false);
    action();
  };

  return (
    <div ref={rootRef} className="relative inline-flex">
      <button
        type="button"
        disabled={disabled}
        onClick={onMain}
        className={`rounded-s-lg ps-3.5 pe-3 ${pad} ${styles.main} disabled:opacity-50 cursor-pointer`}
      >
        {label}
      </button>
      <button
        type="button"
        disabled={disabled}
        aria-label={t("launch.moreOptions")}
        aria-haspopup="menu"
        aria-expanded={open}
        onClick={() => setOpen((v) => !v)}
        className={`rounded-e-lg px-1.5 ${pad} ${styles.main} ${styles.divider} disabled:opacity-50 cursor-pointer`}
      >
        <svg viewBox="0 0 12 12" className="h-3 w-3" aria-hidden="true">
          <path
            d="M3 4.5 6 7.5 9 4.5"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.6"
            strokeLinecap="round"
            strokeLinejoin="round"
          />
        </svg>
      </button>

      {open && (
        <div
          role="menu"
          className={`absolute end-0 z-30 min-w-56 max-w-72 ${placement === "up" ? "bottom-full mb-1" : "top-full mt-1"} overflow-hidden rounded-lg border border-neutral-700 bg-neutral-900 py-1 text-xs text-neutral-200 shadow-xl`}
        >
          {showDesktopEntry && (
            <button
              type="button"
              role="menuitem"
              onClick={() => pick(onMain)}
              className="block w-full px-3 py-1.5 text-start hover:bg-neutral-800 cursor-pointer"
            >
              {t("launch.desktop")}
            </button>
          )}
          <button
            type="button"
            role="menuitem"
            onClick={() => pick(onPickCliFolder)}
            className="block w-full px-3 py-1.5 text-start hover:bg-neutral-800 cursor-pointer"
          >
            {t("launch.cliInFolder")}
            <span className="block text-[10px] text-neutral-500">
              {t("launch.cliInFolderHint")}
            </span>
          </button>
          {recentDirs.slice(0, maxRecent).map((dir) => (
            <button
              key={dir}
              type="button"
              role="menuitem"
              data-tip={dir}
              onClick={() => pick(() => onLaunchCli(dir))}
              className="block w-full truncate px-3 py-1.5 text-start hover:bg-neutral-800 cursor-pointer"
            >
              {t("launch.cliRecent")} <span className="text-[#f0a488]">({folderName(dir)})</span>
            </button>
          ))}
          <div className="my-1 border-t border-neutral-800" />
          <button
            type="button"
            role="menuitem"
            onClick={() => pick(() => onLaunchCli(null))}
            className="block w-full px-3 py-1.5 text-start text-neutral-400 hover:bg-neutral-800 cursor-pointer"
          >
            {t("launch.cliHome")}
            <span className="block text-[10px] text-neutral-500">
              {t("launch.cliHomeHint")}
            </span>
          </button>
        </div>
      )}
    </div>
  );
}

export default LaunchSplitButton;

import type { DefaultInstall } from "../types/profile";
import { AccountLine } from "./AccountLine";
import { BrandMark } from "./BrandMark";
import { LaunchSplitButton } from "./LaunchSplitButton";
import { UsageBars } from "./UsageBars";
import { useT } from "../i18n";

export const DEFAULT_BADGE_COLOR = "#D97757";

export interface DefaultProfileCardProps {
  install: DefaultInstall;
  busy: boolean;
  onLaunch: () => void;
  onStop: () => void;
  onLaunchCli: (dir: string | null) => void;
  onPickCliFolder: () => void;
  onCopyConversation: () => void;
}

/** The default Claude installation: open it, or copy its conversations. */
export function DefaultProfileCard({
  install,
  busy,
  onLaunch,
  onStop,
  onLaunchCli,
  onPickCliFolder,
  onCopyConversation,
}: DefaultProfileCardProps) {
  const t = useT();
  const isRunning = install.pid !== null;
  const name = t("copyConv.defaultName");

  return (
    <article className="rounded-xl border border-neutral-800 bg-neutral-900/75 p-4 transition hover:border-neutral-700">
      <div className="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
        <div className="flex items-start gap-3.5 min-w-0">
          <BrandMark color={DEFAULT_BADGE_COLOR} size={48} label={name} className="shrink-0 shadow-sm" />
          <div className="min-w-0 space-y-1">
            <div className="flex flex-wrap items-center gap-2">
              <h2 className="truncate text-base font-semibold text-neutral-100">{name}</h2>
              <span
                className={`inline-flex items-center gap-1.5 rounded-full px-2 py-0.5 text-xs font-medium ${
                  isRunning
                    ? "bg-emerald-500/15 text-emerald-300 ring-1 ring-emerald-500/30"
                    : "bg-neutral-800 text-neutral-400"
                }`}
              >
                <span
                  className={`h-1.5 w-1.5 rounded-full ${isRunning ? "bg-emerald-400" : "bg-neutral-500"}`}
                />
                {isRunning ? t("status.openPid", { pid: install.pid ?? "" }) : t("status.closed")}
              </span>
              {install.cliRunning && (
                <span className="inline-flex items-center gap-1.5 rounded-full bg-sky-500/15 px-2 py-0.5 text-xs font-medium text-sky-300 ring-1 ring-sky-500/30">
                  <span className="h-1.5 w-1.5 rounded-full bg-sky-400" />
                  {t("status.cliOpen")}
                </span>
              )}
            </div>
            <AccountLine
              profile={{ desktopAccount: install.desktopAccount, cliAccount: null }}
              className="text-xs"
            />
            <UsageBars usage={install.usage} />
          </div>
        </div>

        <div className="flex flex-wrap items-center gap-2 shrink-0">
          <LaunchSplitButton
            label={isRunning ? t("action.show") : t("action.launch")}
            variant={isRunning ? "neutral" : "primary"}
            disabled={busy}
            onMain={onLaunch}
            onLaunchCli={onLaunchCli}
            onPickCliFolder={onPickCliFolder}
          />
          {isRunning && (
            <button
              type="button"
              disabled={busy}
              onClick={onStop}
              data-tip={t("action.stop")}
              aria-label={t("action.stop")}
              className="rounded-lg bg-red-500/15 p-1.5 text-red-300 ring-1 ring-red-500/30 hover:bg-red-500/25 disabled:opacity-50 cursor-pointer"
            >
              <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                <rect x="6" y="6" width="12" height="12" rx="2" />
              </svg>
            </button>
          )}
          <button
            type="button"
            data-tip={t("copyConv.action")}
            disabled={busy}
            onClick={onCopyConversation}
            aria-label={t("copyConv.action")}
            className="rounded-lg border border-neutral-700 p-1.5 text-neutral-300 hover:bg-neutral-800 disabled:opacity-50 cursor-pointer"
          >
            <svg
              width="14"
              height="14"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="2"
              strokeLinecap="round"
              strokeLinejoin="round"
              aria-hidden="true"
            >
              <rect x="9" y="9" width="13" height="13" rx="2" />
              <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
            </svg>
          </button>
        </div>
      </div>
    </article>
  );
}

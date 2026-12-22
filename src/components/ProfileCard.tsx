import { useState } from "react";
import type { Profile } from "../types/profile";
import { AccountLine } from "./AccountLine";
import { BrandMark } from "./BrandMark";
import { LaunchSplitButton } from "./LaunchSplitButton";
import { UsageBars } from "./UsageBars";
import { useT } from "../i18n";

export interface ProfileCardProps {
  profile: Profile;
  isMaster: boolean;
  busy: boolean;
  /** Version being installed while a Claude update runs for this profile. */
  updatingVersion?: string;
  onLaunch: (profileId: string) => void;
  onLaunchCli: (profileId: string, dir: string | null) => void;
  onPickCliFolder: (profile: Profile) => void;
  onFocus: (profileId: string) => void;
  onStop: (profileId: string) => void;
  onApplyUpdate: (profileId: string) => void;
  onEdit: (profile: Profile) => void;
  onCopyConversation: (profile: Profile) => void;
  onDelete: (profileId: string, deleteFiles: boolean) => Promise<void>;
}

export function ProfileCard({
  profile,
  isMaster,
  busy,
  updatingVersion,
  onLaunch,
  onLaunchCli,
  onPickCliFolder,
  onFocus,
  onStop,
  onApplyUpdate,
  onEdit,
  onCopyConversation,
  onDelete,
}: ProfileCardProps) {
  const t = useT();
  const [confirmingDelete, setConfirmingDelete] = useState(false);
  const [deleteFiles, setDeleteFiles] = useState(true);

  const isRunning = profile.status.state === "running";
  const runningPid =
    profile.status.state === "running" ? profile.status.pid : null;

  const handleConfirmDelete = async () => {
    await onDelete(profile.id, deleteFiles);
    setConfirmingDelete(false);
  };

  return (
    <article className="rounded-xl border border-neutral-800 bg-neutral-900/75 p-4 transition hover:border-neutral-700">
      <div className="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
        <div className="flex items-start gap-3.5 min-w-0">
          <BrandMark
            color={profile.badgeColor}
            size={48}
            label={profile.name}
            className="shrink-0 shadow-sm"
          />

          <div className="min-w-0 space-y-1">
            <div className="flex flex-wrap items-center gap-2">
              <h2 className="truncate text-base font-semibold text-neutral-100">
                {profile.name}
              </h2>

              <span
                className={`inline-flex items-center gap-1.5 rounded-full px-2 py-0.5 text-xs font-medium ${
                  isRunning
                    ? "bg-emerald-500/15 text-emerald-300 ring-1 ring-emerald-500/30"
                    : "bg-neutral-800 text-neutral-400"
                }`}
              >
                <span
                  className={`h-1.5 w-1.5 rounded-full ${
                    isRunning ? "bg-emerald-400" : "bg-neutral-500"
                  }`}
                />
                {isRunning ? t("status.openPid", { pid: runningPid ?? "" }) : t("status.closed")}
                {isRunning && profile.desktopVersion ? ` · v${profile.desktopVersion}` : ""}
              </span>

              {(profile.pendingUpdate || updatingVersion) && (
                <button
                  type="button"
                  disabled={busy || !!updatingVersion}
                  onClick={() => onApplyUpdate(profile.id)}
                  className="inline-flex items-center gap-1.5 rounded-full bg-amber-500/15 px-2 py-0.5 text-xs font-medium text-amber-300 ring-1 ring-amber-500/30 hover:bg-amber-500/25 disabled:opacity-50 cursor-pointer"
                >
                  {updatingVersion && (
                    <svg
                      className="h-3 w-3 animate-spin"
                      viewBox="0 0 24 24"
                      fill="none"
                      aria-hidden="true"
                    >
                      <circle cx="12" cy="12" r="9" stroke="currentColor" strokeOpacity="0.3" strokeWidth="3" />
                      <path d="M21 12a9 9 0 0 0-9-9" stroke="currentColor" strokeWidth="3" strokeLinecap="round" />
                    </svg>
                  )}
                  {t("action.update", { version: updatingVersion ?? profile.pendingUpdate ?? "" })}
                </button>
              )}

              {profile.cliRunning && (
                <span className="inline-flex items-center gap-1.5 rounded-full bg-sky-500/15 px-2 py-0.5 text-xs font-medium text-sky-300 ring-1 ring-sky-500/30">
                  <span className="h-1.5 w-1.5 rounded-full bg-sky-400" />
                  {t("status.cliOpen")}
                </span>
              )}

              {isMaster && (
                <span className="inline-flex items-center rounded-full bg-amber-500/15 px-2 py-0.5 text-xs font-medium text-amber-300 ring-1 ring-amber-500/30">
                  {t("profile.master")}
                </span>
              )}
            </div>

            <AccountLine profile={profile} className="text-xs" />

            <UsageBars usage={profile.usage} />

            <p className="truncate text-xs text-neutral-500 font-mono">
              {profile.id} · {profile.claudeConfigDir}
            </p>
          </div>
        </div>

        <div className="flex flex-wrap items-center gap-2 shrink-0">
          {isRunning ? (
            <>
              <LaunchSplitButton
                label={t("action.show")}
                variant="neutral"
                disabled={busy}
                onMain={() => onFocus(profile.id)}
                onLaunchCli={(dir) => onLaunchCli(profile.id, dir)}
                onPickCliFolder={() => onPickCliFolder(profile)}
                recentDirs={profile.cliRecentDirs}
              />
              <button
                type="button"
                disabled={busy}
                onClick={() => onStop(profile.id)}
                data-tip={t("action.stop")}
                aria-label={t("action.stop")}
                className="rounded-lg bg-red-500/15 p-1.5 text-red-300 ring-1 ring-red-500/30 hover:bg-red-500/25 disabled:opacity-50 cursor-pointer"
              >
                <svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                  <rect x="6" y="6" width="12" height="12" rx="2" />
                </svg>
              </button>
            </>
          ) : (
            <LaunchSplitButton
              label={t("action.launch")}
              disabled={busy}
              onMain={() => onLaunch(profile.id)}
              onLaunchCli={(dir) => onLaunchCli(profile.id, dir)}
                onPickCliFolder={() => onPickCliFolder(profile)}
                recentDirs={profile.cliRecentDirs}
            />
          )}

          <button
            type="button"
            disabled={busy}
            onClick={() => onEdit(profile)}
            data-tip={t("action.edit")}
            aria-label={t("action.edit")}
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
              <path d="M12 20h9" />
              <path d="M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4Z" />
            </svg>
          </button>

          <button
            type="button"
            data-tip={t("copyConv.action")}
            disabled={busy}
            onClick={() => onCopyConversation(profile)}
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

          <button
            type="button"
            data-tip={isRunning ? t("profile.stopBeforeDelete") : t("profile.deleteThis")}
            disabled={busy || isRunning}
            onClick={() => setConfirmingDelete((prev) => !prev)}
            aria-label={t("action.delete")}
            className="rounded-lg border border-neutral-800 p-1.5 text-neutral-400 hover:border-red-500/40 hover:text-red-300 disabled:opacity-40 cursor-pointer"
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
              <path d="M3 6h18" />
              <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6" />
              <path d="M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />
              <path d="M10 11v6M14 11v6" />
            </svg>
          </button>
        </div>
      </div>

      {confirmingDelete && (
        <div className="mt-3 flex flex-col gap-3 rounded-lg border border-red-500/30 bg-red-950/20 p-3 sm:flex-row sm:items-center sm:justify-between">
          <div className="space-y-1">
            <p className="text-xs font-medium text-red-200">
              {t("profile.confirmDelete", { name: profile.name })}
            </p>
            <label className="flex items-center gap-2 text-xs text-neutral-300 cursor-pointer">
              <input
                type="checkbox"
                checked={deleteFiles}
                onChange={(e) => setDeleteFiles(e.target.checked)}
                className="rounded border-neutral-600 bg-neutral-900 accent-red-500"
              />
              {t("profile.deleteFiles")}
            </label>
          </div>

          <div className="flex items-center gap-2">
            <button
              type="button"
              disabled={busy}
              onClick={() => setConfirmingDelete(false)}
              className="rounded-lg px-2.5 py-1 text-xs text-neutral-300 hover:bg-neutral-800 cursor-pointer"
            >
              {t("common.cancel")}
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={handleConfirmDelete}
              className="rounded-lg bg-red-600 px-3 py-1 text-xs font-semibold text-white hover:bg-red-500 disabled:opacity-50 cursor-pointer"
            >
              {t("common.confirm")}
            </button>
          </div>
        </div>
      )}
    </article>
  );
}

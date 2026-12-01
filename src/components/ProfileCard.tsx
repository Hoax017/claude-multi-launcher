import { useState } from "react";
import type { Profile } from "../types/profile";
import { AccountLine } from "./AccountLine";
import { BrandMark } from "./BrandMark";
import { LaunchSplitButton } from "./LaunchSplitButton";
import { UsageBars } from "./UsageBars";

export interface ProfileCardProps {
  profile: Profile;
  isMaster: boolean;
  busy: boolean;
  onLaunch: (profileId: string) => void;
  onLaunchCli: (profileId: string, dir: string | null) => void;
  onPickCliFolder: (profile: Profile) => void;
  onFocus: (profileId: string) => void;
  onStop: (profileId: string) => void;
  onEdit: (profile: Profile) => void;
  onDelete: (profileId: string, deleteFiles: boolean) => Promise<void>;
}

export function ProfileCard({
  profile,
  isMaster,
  busy,
  onLaunch,
  onLaunchCli,
  onPickCliFolder,
  onFocus,
  onStop,
  onEdit,
  onDelete,
}: ProfileCardProps) {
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
                {isRunning ? `Ouvert (PID ${runningPid})` : "Fermé"}
              </span>

              {profile.cliRunning && (
                <span className="inline-flex items-center gap-1.5 rounded-full bg-sky-500/15 px-2 py-0.5 text-xs font-medium text-sky-300 ring-1 ring-sky-500/30">
                  <span className="h-1.5 w-1.5 rounded-full bg-sky-400" />
                  CLI ouvert
                </span>
              )}

              {isMaster && (
                <span className="inline-flex items-center rounded-full bg-amber-500/15 px-2 py-0.5 text-xs font-medium text-amber-300 ring-1 ring-amber-500/30">
                  Profil maître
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
                label="Afficher"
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
                className="rounded-lg bg-red-500/15 px-3 py-1.5 text-xs font-medium text-red-300 ring-1 ring-red-500/30 hover:bg-red-500/25 disabled:opacity-50 cursor-pointer"
              >
                Arrêter
              </button>
            </>
          ) : (
            <LaunchSplitButton
              label="Lancer"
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
            className="rounded-lg border border-neutral-700 px-2.5 py-1.5 text-xs font-medium text-neutral-300 hover:bg-neutral-800 disabled:opacity-50 cursor-pointer"
          >
            Modifier
          </button>

          <button
            type="button"
            disabled={busy || isRunning}
            title={
              isRunning
                ? "Arrêtez l'instance avant de supprimer ce profil"
                : "Supprimer ce profil"
            }
            onClick={() => setConfirmingDelete((prev) => !prev)}
            className="rounded-lg border border-neutral-800 px-2.5 py-1.5 text-xs font-medium text-neutral-400 hover:border-red-500/40 hover:text-red-300 disabled:opacity-40 cursor-pointer"
          >
            Supprimer
          </button>
        </div>
      </div>

      {confirmingDelete && (
        <div className="mt-3 flex flex-col gap-3 rounded-lg border border-red-500/30 bg-red-950/20 p-3 sm:flex-row sm:items-center sm:justify-between">
          <div className="space-y-1">
            <p className="text-xs font-medium text-red-200">
              Confirmer la suppression de « {profile.name} » ?
            </p>
            <label className="flex items-center gap-2 text-xs text-neutral-300 cursor-pointer">
              <input
                type="checkbox"
                checked={deleteFiles}
                onChange={(e) => setDeleteFiles(e.target.checked)}
                className="rounded border-neutral-600 bg-neutral-900 accent-red-500"
              />
              Supprimer également les dossiers isolés sur le disque
            </label>
          </div>

          <div className="flex items-center gap-2">
            <button
              type="button"
              disabled={busy}
              onClick={() => setConfirmingDelete(false)}
              className="rounded-lg px-2.5 py-1 text-xs text-neutral-300 hover:bg-neutral-800 cursor-pointer"
            >
              Annuler
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={handleConfirmDelete}
              className="rounded-lg bg-red-600 px-3 py-1 text-xs font-semibold text-white hover:bg-red-500 disabled:opacity-50 cursor-pointer"
            >
              Confirmer
            </button>
          </div>
        </div>
      )}
    </article>
  );
}

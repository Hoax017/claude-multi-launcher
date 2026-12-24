import { useEffect, useState } from "react";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import type { Profile } from "../types/profile";
import { BrandMark } from "./BrandMark";
import { isMac } from "../lib/platform";
import { useT } from "../i18n";

export function folderName(path: string): string {
  const parts = path.replace(/[\\/]+$/, "").split(/[\\/]/);
  return parts[parts.length - 1] || path;
}

export interface CliLaunchModalProps {
  profile: Pick<Profile, "id" | "name" | "badgeColor" | "cliRecentDirs"> | null;
  busy: boolean;
  onClose: () => void;
  onLaunch: (profileId: string, dir: string) => Promise<void>;
}

/** Asks which folder to open Claude Code (CLI) in for a profile. */
export function CliLaunchModal({ profile, busy, onClose, onLaunch }: CliLaunchModalProps) {
  const t = useT();
  const [dir, setDir] = useState("");

  useEffect(() => {
    if (profile) setDir(profile.cliRecentDirs[0] ?? "");
  }, [profile]);

  useEffect(() => {
    if (!profile) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [profile, onClose]);

  if (!profile) return null;

  const browse = async () => {
    try {
      const picked = await openDialog({
        directory: true,
        multiple: false,
        title: t("cli.dialogTitle"),
        defaultPath: dir.trim() || undefined,
      });
      if (typeof picked === "string") setDir(picked);
    } catch {
      /* dialog closed */
    }
  };

  const submit = async () => {
    const path = dir.trim();
    if (!path) return;
    await onLaunch(profile.id, path);
  };

  return (
    <div className="modal-overlay fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-xs">
      <div className="w-full max-w-md rounded-2xl border border-neutral-800 bg-neutral-900 p-5 shadow-2xl">
        <div className="flex items-center gap-3 border-b border-neutral-800 pb-3">
          <BrandMark color={profile.badgeColor} size={32} label={profile.name} />
          <div className="min-w-0 flex-1">
            <h2 className="text-sm font-semibold text-neutral-100">{t("cli.title")}</h2>
            <p className="truncate text-[11px] text-neutral-400">{profile.name}</p>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="rounded-lg px-2 py-1 text-xs text-neutral-400 hover:bg-neutral-800 cursor-pointer"
          >
            {t("common.close")}
          </button>
        </div>

        <form
          className="mt-4 space-y-3 text-xs"
          onSubmit={(e) => {
            e.preventDefault();
            void submit();
          }}
        >
          <label className="block text-neutral-300" htmlFor="cli-dir">
            {t("cli.folder")}
          </label>
          <div className="flex gap-2">
            <input
              id="cli-dir"
              autoFocus
              value={dir}
              onChange={(e) => setDir(e.target.value)}
              placeholder={isMac ? t("cli.placeholderMac") : t("cli.placeholderWin")}
              className="min-w-0 flex-1 rounded-lg border border-neutral-700 bg-neutral-950 px-2.5 py-1.5 font-mono text-[11px] text-neutral-100 placeholder:text-neutral-600 focus:border-[#D97757] focus:outline-none"
            />
            <button
              type="button"
              onClick={browse}
              className="shrink-0 rounded-lg border border-neutral-700 px-2.5 py-1.5 text-neutral-200 hover:bg-neutral-800 cursor-pointer"
            >
              {t("common.browse")}
            </button>
          </div>

          {profile.cliRecentDirs.length > 0 && (
            <div className="space-y-1">
              <p className="text-[11px] text-neutral-500">{t("cli.recent")}</p>
              <div className="flex flex-wrap gap-1.5">
                {profile.cliRecentDirs.map((d) => (
                  <button
                    key={d}
                    type="button"
                    data-tip={d}
                    onClick={() => setDir(d)}
                    className={`rounded-md border px-2 py-0.5 text-[11px] cursor-pointer ${
                      d === dir
                        ? "border-[#D97757] text-[#f0a488]"
                        : "border-neutral-700 text-neutral-300 hover:bg-neutral-800"
                    }`}
                  >
                    {folderName(d)}
                  </button>
                ))}
              </div>
            </div>
          )}

          <p className="text-[11px] text-neutral-500">
            {t("cli.trustNote")}
          </p>

          <div className="flex justify-end gap-2 pt-1">
            <button
              type="button"
              onClick={onClose}
              className="rounded-lg px-3 py-1.5 text-neutral-300 hover:bg-neutral-800 cursor-pointer"
            >
              {t("common.cancel")}
            </button>
            <button
              type="submit"
              disabled={busy || !dir.trim()}
              className="rounded-lg bg-[#D97757] px-4 py-1.5 font-semibold text-white hover:bg-[#c56748] disabled:opacity-50 cursor-pointer"
            >
              {t("cli.submit")}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}

export default CliLaunchModal;

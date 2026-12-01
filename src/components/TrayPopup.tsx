import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { emit } from "@tauri-apps/api/event";
import { tauriApi } from "../lib/tauriApi";
import { setLanguage, useT } from "../i18n";
import type { Profile } from "../types/profile";
import { AccountLine } from "./AccountLine";
import { BrandMark } from "./BrandMark";
import { LaunchSplitButton } from "./LaunchSplitButton";
import { UsageBars } from "./UsageBars";

/** Compact launcher shown above the tray icon (left click). */
export function TrayPopup() {
  const t = useT();
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [busyId, setBusyId] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const panelRef = useRef<HTMLDivElement>(null);
  // While a launch menu is open the panel gets extra room so the menu is not clipped.
  const [menuOpen, setMenuOpen] = useState(false);

  // The folder chooser lives in the main window (more room, native dialog).
  const openCliChooser = async (profileId: string) => {
    await tauriApi.showMainWindow();
    await emit("open-cli-chooser", profileId);
  };

  const refresh = useCallback(async () => {
    try {
      setProfiles(await tauriApi.listProfiles());
    } catch (err) {
      setError(String(err));
    }
  }, []);

  // Separate webview: follow the language saved in settings.
  useEffect(() => {
    void tauriApi
      .getSettings()
      .then((s) => setLanguage(s.language))
      .catch(() => {});
    const unlisten = tauriApi.onSettingsChanged((s) => setLanguage(s.language));
    return () => {
      void unlisten.then((fn) => fn());
    };
  }, []);

  useEffect(() => {
    void refresh();
    const unlisten = tauriApi.onProfilesStatusChanged(() => void refresh());
    const onFocus = () => {
      setError(null);
      void refresh();
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") void tauriApi.hideTrayPopup();
    };
    window.addEventListener("focus", onFocus);
    window.addEventListener("keydown", onKey);
    return () => {
      void unlisten.then((fn) => fn());
      window.removeEventListener("focus", onFocus);
      window.removeEventListener("keydown", onKey);
    };
  }, [refresh]);

  // Fit the native window to the panel's height.
  useLayoutEffect(() => {
    const el = panelRef.current;
    if (!el) return;
    const fit = () => void tauriApi.resizeTrayPopup(Math.ceil(el.offsetHeight) + 2);
    fit();
    const observer = new ResizeObserver(fit);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);

  const run = async (id: string, action: () => Promise<unknown>) => {
    setBusyId(id);
    setError(null);
    try {
      await action();
      await refresh();
    } catch (err) {
      setError(String(err));
    } finally {
      setBusyId(null);
    }
  };

  const runningCount = profiles.filter((p) => p.status.state === "running").length;

  return (
    <div className="p-px">
      <div
        ref={panelRef}
        className="overflow-hidden rounded-2xl border border-neutral-700/70 bg-neutral-900/95 text-neutral-100 shadow-2xl backdrop-blur-md select-none"
      >
        <header className="flex items-center gap-3 px-4 pt-4 pb-3">
          <BrandMark rainbow size={30} className="shrink-0" />
          <div className="min-w-0 flex-1">
            <p className="text-sm font-semibold leading-tight">Claude Launcher</p>
            <p className="text-[11px] text-neutral-400">
              {runningCount === 0
                ? t("tray.noneOpen")
                : t("tray.open", { count: runningCount })}
            </p>
          </div>
          <button
            type="button"
            title={t("common.close")}
            onClick={() => void tauriApi.hideTrayPopup()}
            className="rounded-lg px-2 py-1 text-xs text-neutral-500 hover:bg-neutral-800 hover:text-neutral-200 cursor-pointer"
          >
            Esc
          </button>
        </header>

        <ul className="space-y-1 px-2">
          {profiles.length === 0 && (
            <li className="rounded-xl px-3 py-4 text-center text-xs text-neutral-500">
              {t("tray.empty")}
            </li>
          )}
          {profiles.map((profile) => {
            const running = profile.status.state === "running";
            const busy = busyId === profile.id;
            return (
              <li
                key={profile.id}
                className="group flex items-center gap-3 rounded-xl px-2.5 py-2 hover:bg-neutral-800/70"
              >
                <div className="relative shrink-0">
                  <BrandMark color={profile.badgeColor} size={34} label={profile.name} />
                  <span
                    className={`absolute -right-0.5 -bottom-0.5 h-3 w-3 rounded-full border-2 border-neutral-900 ${
                      running ? "bg-emerald-400" : "bg-neutral-600"
                    }`}
                  />
                </div>
                <div className="min-w-0 flex-1">
                  <p className="truncate text-[13px] font-medium">{profile.name}</p>
                  <p className={`text-[11px] ${running ? "text-emerald-400" : "text-neutral-500"}`}>
                    {running ? t("status.open") : t("status.closed")}
                    {profile.cliRunning && (
                      <span className="text-sky-400"> · {t("status.cliOpen")}</span>
                    )}
                  </p>
                  <AccountLine profile={profile} className="text-[11px]" />
                  <div className="pt-1">
                    <UsageBars usage={profile.usage} compact />
                  </div>
                </div>
                {running ? (
                  <div className="flex shrink-0 items-center gap-1">
                    <LaunchSplitButton
                      label={t("action.show")}
                      variant="neutral"
                      size="sm"
                      placement="down"
                      disabled={busy}
                      onMain={() => run(profile.id, () => tauriApi.focusProfile(profile.id))}
                      onLaunchCli={(dir) => run(profile.id, () => tauriApi.launchProfileCli(profile.id, dir))}
                      onPickCliFolder={() => void openCliChooser(profile.id)}
                      recentDirs={profile.cliRecentDirs}
                      maxRecent={4}
                      onOpenChange={setMenuOpen}
                    />
                    <button
                      type="button"
                      title={t("action.stop")}
                      disabled={busy}
                      onClick={() => run(profile.id, () => tauriApi.stopProfile(profile.id))}
                      className="rounded-lg px-2 py-1 text-[11px] text-neutral-500 hover:bg-red-950/60 hover:text-red-300 disabled:opacity-50 cursor-pointer"
                    >
                      {t("action.stop")}
                    </button>
                  </div>
                ) : (
                  <div className="shrink-0">
                  <LaunchSplitButton
                    label={busy ? "..." : t("action.launch")}
                    size="sm"
                    placement="down"
                    disabled={busy}
                    onMain={() => run(profile.id, () => tauriApi.launchProfile(profile.id))}
                    onLaunchCli={(dir) => run(profile.id, () => tauriApi.launchProfileCli(profile.id, dir))}
                      onPickCliFolder={() => void openCliChooser(profile.id)}
                      recentDirs={profile.cliRecentDirs}
                      maxRecent={4}
                      onOpenChange={setMenuOpen}
                  />
                  </div>
                )}
              </li>
            );
          })}
        </ul>

        {error && <p className="px-4 pt-2 text-[11px] text-red-400">{error}</p>}

        {menuOpen && <div aria-hidden="true" className="h-56" />}

        <footer className="mt-2 flex items-center gap-1 border-t border-neutral-800 px-2 py-2">
          <button
            type="button"
            disabled={profiles.length === 0 || busyId !== null}
            onClick={() => run("__next", () => tauriApi.switchToNextProfile())}
            className="flex-1 rounded-lg px-2 py-1.5 text-[11px] text-neutral-300 hover:bg-neutral-800 disabled:opacity-40 cursor-pointer"
          >
            {t("app.nextProfile")}
          </button>
          <button
            type="button"
            onClick={() => void tauriApi.showMainWindow()}
            className="flex-1 rounded-lg px-2 py-1.5 text-[11px] text-neutral-300 hover:bg-neutral-800 cursor-pointer"
          >
            {t("tray.manager")}
          </button>
          <button
            type="button"
            onClick={() => void tauriApi.quitApp()}
            className="rounded-lg px-2.5 py-1.5 text-[11px] text-neutral-500 hover:bg-neutral-800 hover:text-red-300 cursor-pointer"
          >
            {t("tray.quit")}
          </button>
        </footer>
      </div>
    </div>
  );
}

export default TrayPopup;

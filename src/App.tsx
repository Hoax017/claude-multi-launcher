import { useCallback, useEffect, useState } from "react";
import {
  AddProfileModal,
  type ProfileModalMode,
} from "./components/AddProfileModal";
import { BrandMark } from "./components/BrandMark";
import {
  DEFAULT_BADGE_COLOR,
  DefaultProfileCard,
} from "./components/DefaultProfileCard";
import { ProfileCard } from "./components/ProfileCard";
import {
  CliLaunchModal,
  folderName,
  type CliLaunchModalProps,
} from "./components/CliLaunchModal";
import {
  CopyConversationModal,
  DEFAULT_SOURCE_ID,
  type CopySource,
} from "./components/CopyConversationModal";
import { SettingsModal } from "./components/SettingsModal";
import { TitleBar } from "./components/TitleBar";
import { VersionBadge } from "./components/VersionBadge";
import { ReleaseNotesModal } from "./components/ReleaseNotesModal";
import {
  applyAppearance,
  DEFAULT_WINDOW_BLUR,
  DEFAULT_WINDOW_OPACITY,
} from "./lib/appearance";
import {
  checkForUpdate,
  installUpdate,
  openReleaseUrl,
  type InstallProgress,
  UPDATE_CHECK_INTERVAL_MS,
  type UpdateInfo,
} from "./lib/updates";
import { tauriApi } from "./lib/tauriApi";
import { listen } from "@tauri-apps/api/event";
import { setLanguage, useT } from "./i18n";
import type {
  AppPaths,
  AppSettings,
  DefaultInstall,
  ExistingSessionInfo,
  ImportSources,
  Profile,
} from "./types/profile";

const DEFAULT_SETTINGS: AppSettings = {
  claudeExecutablePath: null,
  launchAtStartup: false,
  masterProfileId: null,
  syncOptions: {
    syncClaudeMd: false,
    syncMcpServers: false,
    syncSkillsAndCommands: false,
  },
  language: "en",
  windowBlur: DEFAULT_WINDOW_BLUR,
  windowOpacity: DEFAULT_WINDOW_OPACITY,
  checkUpdates: true,
  liveUsage: false,
};

function withoutKey(m: Record<string, string>, key: string) {
  const { [key]: _removed, ...rest } = m;
  return rest;
}

export function App() {
  const t = useT();
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  useEffect(() => {
    applyAppearance(settings.windowBlur, settings.windowOpacity);
  }, [settings.windowBlur, settings.windowOpacity]);
  const [appPaths, setAppPaths] = useState<AppPaths | null>(null);
  const [existingSession, setExistingSession] =
    useState<ExistingSessionInfo | null>(null);

  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [updatingIds, setUpdatingIds] = useState<Record<string, string>>({});
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [noticeMsg, setNoticeMsg] = useState<string | null>(null);

  const [modalOpen, setModalOpen] = useState(false);
  const [modalMode, setModalMode] = useState<ProfileModalMode>("create");
  const [editingProfile, setEditingProfile] = useState<Profile | null>(null);
  const [cliChooserProfile, setCliChooserProfile] =
    useState<CliLaunchModalProps["profile"]>(null);
  const [copySource, setCopySource] = useState<CopySource | null>(null);
  const [defaultInstall, setDefaultInstall] = useState<DefaultInstall | null>(null);

  // The status monitor only watches profiles: poll the default installation.
  useEffect(() => {
    const read = () =>
      void tauriApi.getDefaultInstall().then(setDefaultInstall).catch(() => {});
    read();
    const timer = window.setInterval(() => {
      if (!document.hidden) read();
    }, 3000);
    return () => window.clearInterval(timer);
  }, []);

  // The tray popup asks the main window to show the CLI folder chooser.
  useEffect(() => {
    const unlisten = listen<string>("open-cli-chooser", async (event) => {
      const list = await tauriApi.listProfiles();
      setProfiles(list);
      setCliChooserProfile(list.find((p) => p.id === event.payload) ?? null);
    });
    return () => {
      void unlisten.then((fn) => fn());
    };
  }, []);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [update, setUpdate] = useState<UpdateInfo | null>(null);
  const [installing, setInstalling] = useState<InstallProgress | null>(null);
  const [notesOpen, setNotesOpen] = useState(false);

  // In-app update; falls back to the download link when it does not apply
  // (release without updater files, portable exe, deb or rpm).
  const handleInstallUpdate = async (info: UpdateInfo) => {
    setInstalling({ phase: "downloading", percent: null });
    try {
      const installed = await installUpdate(setInstalling);
      if (!installed) {
        setInstalling(null);
        await openReleaseUrl(info.downloadUrl);
      }
    } catch (err) {
      setInstalling(null);
      setErrorMsg(`${t("update.failed")} ${String(err)}`);
    }
  };

  // Update check at startup, then every 24 h while the app keeps running.
  useEffect(() => {
    if (loading || !settings.checkUpdates) return;
    const run = () =>
      void checkForUpdate()
        .then(({ update: found }) => {
          if (found && localStorage.getItem("dismissedUpdate") !== found.version) {
            setUpdate(found);
          }
        })
        .catch(() => {});
    run();
    const timer = window.setInterval(run, UPDATE_CHECK_INTERVAL_MS);
    return () => window.clearInterval(timer);
  }, [loading, settings.checkUpdates]);

  const loadAll = useCallback(async () => {
    try {
      const [nextProfiles, nextSettings, nextPaths] = await Promise.all([
        tauriApi.listProfiles(),
        tauriApi.getSettings(),
        tauriApi.getAppPaths(),
      ]);
      setProfiles(nextProfiles);
      setSettings(nextSettings);
      setLanguage(nextSettings.language);
      setAppPaths(nextPaths);
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void loadAll();

    let unlistenStatus: (() => void) | undefined;
    let unlistenTrayError: (() => void) | undefined;
    let unlistenSettings: (() => void) | undefined;

    void tauriApi.onSettingsChanged((next) => {
      setSettings(next);
      setLanguage(next.language);
    }).then((fn) => {
      unlistenSettings = fn;
    });

    void tauriApi.onProfilesStatusChanged(() => {
      void tauriApi.listProfiles().then(setProfiles).catch(() => {});
    }).then((fn) => {
      unlistenStatus = fn;
    });

    let unlistenUpdate: (() => void) | undefined;
    void listen<string>("profile-update-finished", (event) => {
      setUpdatingIds((m) => withoutKey(m, event.payload));
    }).then((fn) => {
      unlistenUpdate = fn;
    });

    void tauriApi.onTrayError((msg) => {
      setErrorMsg(msg);
    }).then((fn) => {
      unlistenTrayError = fn;
    });

    return () => {
      unlistenStatus?.();
      unlistenUpdate?.();
      unlistenTrayError?.();
      unlistenSettings?.();
    };
  }, [loadAll]);

  const runAction = async (fn: () => Promise<void>) => {
    setBusy(true);
    setErrorMsg(null);
    setNoticeMsg(null);
    try {
      await fn();
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setBusy(false);
    }
  };

  const openCreateModal = () => {
    setEditingProfile(null);
    setModalMode("create");
    setModalOpen(true);
  };

  const openEditModal = (profile: Profile) => {
    setEditingProfile(profile);
    setModalMode("edit");
    setModalOpen(true);
  };

  const openImportModal = async () => {
    await runAction(async () => {
      const info = await tauriApi.detectExistingSessionInfo();
      setExistingSession(info);
      setEditingProfile(null);
      setModalMode("import");
      setModalOpen(true);
    });
  };

  const handleModalSubmit = async (payload: {
    name: string;
    badgeColor: string;
    mode: ProfileModalMode;
    profileId?: string;
    sources?: ImportSources;
    envVars: Record<string, string>;
    envApplyToDesktop: boolean;
  }) => {
    const saveEnv = async (id: string, isNew: boolean) => {
      if (isNew && Object.keys(payload.envVars).length === 0 && !payload.envApplyToDesktop) {
        return;
      }
      await tauriApi.updateProfileEnv(id, payload.envVars, payload.envApplyToDesktop);
    };
    await runAction(async () => {
      if (payload.mode === "edit" && payload.profileId) {
        await tauriApi.updateProfile({
          id: payload.profileId,
          name: payload.name,
          badgeColor: payload.badgeColor,
        });
        await saveEnv(payload.profileId, false);
        setNoticeMsg(t("notice.profileUpdated", { name: payload.name }));
      } else if (payload.mode === "import") {
        const res = await tauriApi.importExistingAccount(
          {
            name: payload.name,
            badgeColor: payload.badgeColor,
          },
          payload.sources
        );
        await saveEnv(res.profile.id, true);
        setNoticeMsg(
          t("notice.accountImported", { name: res.profile.name, count: res.copiedFiles })
        );
      } else {
        const created = await tauriApi.createProfile({
          name: payload.name,
          badgeColor: payload.badgeColor,
        });
        await saveEnv(created.id, true);
        setNoticeMsg(t("notice.profileCreated", { name: created.name }));
      }
      setModalOpen(false);
      setProfiles(await tauriApi.listProfiles());
    });
  };

  const handleLaunch = (profileId: string) =>
    runAction(async () => {
      const res = await tauriApi.launchProfile(profileId);
      setProfiles(await tauriApi.listProfiles());
      setNoticeMsg(
        res.alreadyRunning
          ? t("notice.alreadyRunning", { pid: res.pid })
          : t("notice.launched", { pid: res.pid })
      );
    });

  const handleLaunchCli = (profileId: string, dir: string | null) =>
    runAction(async () => {
      await tauriApi.launchProfileCli(profileId, dir);
      setProfiles(await tauriApi.listProfiles());
      setNoticeMsg(
        dir
          ? t("notice.cliOpenedIn", { folder: folderName(dir) })
          : t("notice.cliOpened")
      );
    });

  const handleFocus = (profileId: string) =>
    runAction(async () => {
      await tauriApi.focusProfile(profileId);
    });

  const handleApplyUpdate = (profileId: string) =>
    runAction(async () => {
      let version: string;
      try {
        version = await tauriApi.applyProfileUpdate(profileId);
      } catch (e) {
        setUpdatingIds((m) => withoutKey(m, profileId));
        throw e;
      }
      setUpdatingIds((m) => ({ ...m, [profileId]: version }));
      // Safety net if the backend never reports the end of the update.
      window.setTimeout(
        () => setUpdatingIds((m) => withoutKey(m, profileId)),
        150_000
      );
      setProfiles(await tauriApi.listProfiles());
      setNoticeMsg(t("notice.updating", { version }));
    });

  const handleStop = (profileId: string) =>
    runAction(async () => {
      await tauriApi.stopProfile(profileId);
      setProfiles(await tauriApi.listProfiles());
      setNoticeMsg(t("notice.stopped"));
    });

  const handleDelete = (profileId: string, deleteFiles: boolean) =>
    runAction(async () => {
      await tauriApi.deleteProfile(profileId, deleteFiles);
      const [nextProfiles, nextSettings] = await Promise.all([
        tauriApi.listProfiles(),
        tauriApi.getSettings(),
      ]);
      setProfiles(nextProfiles);
      setSettings(nextSettings);
      setNoticeMsg(t("notice.deleted"));
    });

  const handleSwitchNext = () =>
    runAction(async () => {
      const res = await tauriApi.switchToNextProfile();
      setProfiles(await tauriApi.listProfiles());
      setNoticeMsg(t("notice.switched", { pid: res.pid }));
    });

  const handleSaveSettings = (next: AppSettings) =>
    runAction(async () => {
      const saved = await tauriApi.updateSettings(next);
      setSettings(saved);
      setLanguage(saved.language);
      setSettingsOpen(false);
      setNoticeMsg(t("notice.settingsSaved"));
    });

  const runningCount = profiles.filter(
    (p) => p.status.state === "running"
  ).length;

  return (
    <div className="app-shell text-neutral-100">
      <TitleBar />
      <div className="mx-auto max-w-4xl px-5 py-6 space-y-6">
        <header className="flex flex-col gap-4 border-b border-neutral-800/80 pb-5 sm:flex-row sm:items-center sm:justify-between">
          <div className="flex items-center gap-3.5">
            <BrandMark rainbow size={44} className="shrink-0 shadow-md" />
            <div>
              <h1 className="text-lg font-semibold tracking-tight text-neutral-100">
                Claude Multi-Account Launcher
              </h1>
              <p className="text-xs text-neutral-400">
                {t("app.summary", { running: runningCount, count: profiles.length })}
              </p>
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <button
              type="button"
              disabled={busy || profiles.length === 0}
              onClick={handleSwitchNext}
              className="rounded-lg border border-neutral-700 bg-neutral-900 px-3 py-2 text-xs font-medium text-neutral-200 hover:bg-neutral-800 disabled:opacity-40 cursor-pointer"
            >
              {t("app.nextProfile")}
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={openImportModal}
              className="rounded-lg border border-neutral-700 bg-neutral-900 px-3 py-2 text-xs font-medium text-neutral-200 hover:bg-neutral-800 disabled:opacity-40 cursor-pointer"
            >
              {t("app.importAccount")}
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={openCreateModal}
              className="rounded-lg bg-[#D97757] px-3.5 py-2 text-xs font-semibold text-white hover:bg-[#c56748] disabled:opacity-50 cursor-pointer"
            >
              {t("app.newProfile")}
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={() => setSettingsOpen(true)}
              data-tip={t("app.settings")}
              aria-label={t("app.settings")}
              className="rounded-lg border border-neutral-800 bg-neutral-900 p-2 text-neutral-300 hover:bg-neutral-800 cursor-pointer"
            >
              <svg
                width="16"
                height="16"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                strokeLinecap="round"
                strokeLinejoin="round"
                aria-hidden="true"
              >
                <path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" />
                <circle cx="12" cy="12" r="3" />
              </svg>
            </button>
          </div>
        </header>

        {update && (
          <div
            role="status"
            className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-[#D97757]/40 bg-[#D97757]/10 px-4 py-3 text-xs text-neutral-100"
          >
            <span>{t("update.available", { version: update.version })}</span>
            <div className="flex items-center gap-2 shrink-0">
              <button
                type="button"
                disabled={installing !== null}
                onClick={() => void handleInstallUpdate(update)}
                className="rounded-md bg-[#D97757] px-3 py-1.5 font-semibold text-white hover:bg-[#c56748] cursor-pointer disabled:cursor-default disabled:opacity-80"
              >
                {installing === null
                  ? t("update.install")
                  : installing.phase === "installing"
                    ? t("update.installing")
                    : installing.percent === null
                      ? t("update.downloading")
                      : `${t("update.downloading")} ${installing.percent} %`}
              </button>
              <button
                type="button"
                onClick={() => setNotesOpen(true)}
                className="rounded-md px-2.5 py-1.5 text-neutral-300 hover:bg-white/10 hover:text-white cursor-pointer"
              >
                {t("update.notes")}
              </button>
              <button
                type="button"
                disabled={installing !== null}
                onClick={() => {
                  localStorage.setItem("dismissedUpdate", update.version);
                  setUpdate(null);
                }}
                className="rounded-md px-2.5 py-1.5 text-neutral-400 hover:bg-white/10 hover:text-white cursor-pointer disabled:cursor-default disabled:opacity-50"
              >
                {t("update.later")}
              </button>
            </div>
          </div>
        )}

        {errorMsg && (
          <div
            role="alert"
            className="flex items-center justify-between gap-3 rounded-xl border border-red-500/40 bg-red-950/30 px-4 py-3 text-xs text-red-200"
          >
            <span>{errorMsg}</span>
            <div className="flex items-center gap-2 shrink-0">
              {(errorMsg.toLowerCase().includes("claude.exe") ||
                errorMsg.toLowerCase().includes("claude.app")) && (
                <button
                  type="button"
                  onClick={() => setSettingsOpen(true)}
                  className="rounded-md bg-red-500/20 px-2.5 py-1 font-medium text-red-100 hover:bg-red-500/30 cursor-pointer"
                >
                  {t("app.configure")}
                </button>
              )}
              <button
                type="button"
                onClick={() => setErrorMsg(null)}
                className="text-red-300 hover:text-white cursor-pointer"
              >
                {t("common.close")}
              </button>
            </div>
          </div>
        )}

        {noticeMsg && (
          <div className="flex items-center justify-between gap-3 rounded-xl border border-emerald-500/30 bg-emerald-950/25 px-4 py-2.5 text-xs text-emerald-200">
            <span>{noticeMsg}</span>
            <button
              type="button"
              onClick={() => setNoticeMsg(null)}
              className="text-emerald-300 hover:text-white cursor-pointer"
            >
              {t("common.close")}
            </button>
          </div>
        )}

        <section className="space-y-3">
          {loading ? (
            <div className="rounded-xl border border-neutral-800 bg-neutral-900/40 p-8 text-center text-sm text-neutral-400">
              {t("app.loading")}
            </div>
          ) : profiles.length === 0 ? (
            <div className="rounded-2xl border border-dashed border-neutral-800 bg-neutral-900/30 p-10 text-center space-y-4">
              <div className="flex justify-center">
                <BrandMark rainbow size={64} />
              </div>
              <div className="space-y-1">
                <h2 className="text-base font-medium text-neutral-200">
                  {t("app.emptyTitle")}
                </h2>
                <p className="text-xs text-neutral-400 max-w-md mx-auto">
                  {t("app.emptyBody")}
                </p>
              </div>
              <div className="flex items-center justify-center gap-2.5 pt-1">
                <button
                  type="button"
                  onClick={openImportModal}
                  className="rounded-lg border border-neutral-700 px-3.5 py-2 text-xs font-medium text-neutral-200 hover:bg-neutral-800 cursor-pointer"
                >
                  {t("app.importExisting")}
                </button>
                <button
                  type="button"
                  onClick={openCreateModal}
                  className="rounded-lg bg-[#D97757] px-4 py-2 text-xs font-semibold text-white hover:bg-[#c56748] cursor-pointer"
                >
                  {t("app.createProfile")}
                </button>
              </div>
            </div>
          ) : (
            <>
            {defaultInstall && (
              <DefaultProfileCard
                install={defaultInstall}
                busy={busy}
                onLaunch={() =>
                  void runAction(() => tauriApi.launchDefaultInstall())
                }
                onStop={() => void runAction(() => tauriApi.stopDefaultInstall())}
                onLaunchCli={(dir) => void handleLaunchCli(DEFAULT_SOURCE_ID, dir)}
                onPickCliFolder={() =>
                  setCliChooserProfile({
                    id: DEFAULT_SOURCE_ID,
                    name: t("copyConv.defaultName"),
                    badgeColor: DEFAULT_BADGE_COLOR,
                    cliRecentDirs: [],
                  })
                }
                onCopyConversation={() =>
                  setCopySource({
                    id: DEFAULT_SOURCE_ID,
                    name: t("copyConv.defaultName"),
                    badgeColor: DEFAULT_BADGE_COLOR,
                  })
                }
              />
            )}
            {profiles.map((profile) => (
              <ProfileCard
                key={profile.id}
                profile={profile}
                isMaster={settings.masterProfileId === profile.id}
                busy={busy}
                updatingVersion={updatingIds[profile.id]}
                onLaunch={handleLaunch}
                onLaunchCli={handleLaunchCli}
                onPickCliFolder={setCliChooserProfile}
                onFocus={handleFocus}
                onStop={handleStop}
                onApplyUpdate={handleApplyUpdate}
                onEdit={openEditModal}
                onCopyConversation={setCopySource}
                onDelete={handleDelete}
              />
            ))}
            </>
          )}
        </section>
      </div>

      <AddProfileModal
        open={modalOpen}
        mode={modalMode}
        initialProfile={editingProfile}
        existingSession={existingSession}
        busy={busy}
        onClose={() => setModalOpen(false)}
        onSubmit={handleModalSubmit}
      />

      <CliLaunchModal
        profile={cliChooserProfile}
        busy={busy}
        onClose={() => setCliChooserProfile(null)}
        onLaunch={async (profileId, dir) => {
          await handleLaunchCli(profileId, dir);
          setCliChooserProfile(null);
        }}
      />

      <CopyConversationModal
        source={copySource}
        profiles={profiles}
        onClose={() => setCopySource(null)}
        onCopied={(report) => {
          setCopySource(null);
          setErrorMsg(
            report.failed.length > 0
              ? t("copyConv.failed", {
                  list: report.failed.map(([name, err]) => `${name}: ${err}`).join(" ; "),
                })
              : null
          );
          if (report.copied.length === 0) {
            setNoticeMsg(null);
            return;
          }
          const parts = [t("copyConv.done", { list: report.copied.join(", ") })];
          if (report.cliOnly.length > 0) {
            parts.push(t("copyConv.cliOnly", { list: report.cliOnly.join(", ") }));
          }
          if (report.restartNeeded.length > 0) {
            parts.push(t("copyConv.restart", { list: report.restartNeeded.join(", ") }));
          }
          setNoticeMsg(parts.join(" "));
        }}
      />

      <SettingsModal
        open={settingsOpen}
        settings={settings}
        appPaths={appPaths}
        profiles={profiles}
        busy={busy}
        onClose={() => setSettingsOpen(false)}
        onSave={handleSaveSettings}
        onDetectClaude={() => tauriApi.detectClaudePath()}
        onUpdateFound={(found) => {
          localStorage.removeItem("dismissedUpdate");
          setUpdate(found);
          setSettingsOpen(false);
        }}
      />

      {update && notesOpen && (
        <ReleaseNotesModal
          update={update}
          onClose={() => setNotesOpen(false)}
          onOpenOnGitHub={() => void openReleaseUrl(update.releaseUrl).catch((e) => setErrorMsg(String(e)))}
        />
      )}

      <VersionBadge />
    </div>
  );
}

export default App;

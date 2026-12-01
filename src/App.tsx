import { useCallback, useEffect, useState } from "react";
import {
  AddProfileModal,
  type ProfileModalMode,
} from "./components/AddProfileModal";
import { BrandMark } from "./components/BrandMark";
import { ProfileCard } from "./components/ProfileCard";
import { CliLaunchModal, folderName } from "./components/CliLaunchModal";
import { SettingsModal } from "./components/SettingsModal";
import { tauriApi } from "./lib/tauriApi";
import { listen } from "@tauri-apps/api/event";
import type {
  AppPaths,
  AppSettings,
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
};

export function App() {
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  const [appPaths, setAppPaths] = useState<AppPaths | null>(null);
  const [existingSession, setExistingSession] =
    useState<ExistingSessionInfo | null>(null);

  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [noticeMsg, setNoticeMsg] = useState<string | null>(null);

  const [modalOpen, setModalOpen] = useState(false);
  const [modalMode, setModalMode] = useState<ProfileModalMode>("create");
  const [editingProfile, setEditingProfile] = useState<Profile | null>(null);
  const [cliChooserProfile, setCliChooserProfile] = useState<Profile | null>(null);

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

  const loadAll = useCallback(async () => {
    try {
      const [nextProfiles, nextSettings, nextPaths] = await Promise.all([
        tauriApi.listProfiles(),
        tauriApi.getSettings(),
        tauriApi.getAppPaths(),
      ]);
      setProfiles(nextProfiles);
      setSettings(nextSettings);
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

    void tauriApi.onProfilesStatusChanged(() => {
      void tauriApi.listProfiles().then(setProfiles).catch(() => {});
    }).then((fn) => {
      unlistenStatus = fn;
    });

    void tauriApi.onTrayError((msg) => {
      setErrorMsg(msg);
    }).then((fn) => {
      unlistenTrayError = fn;
    });

    return () => {
      unlistenStatus?.();
      unlistenTrayError?.();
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
        setNoticeMsg(`Profil « ${payload.name} » mis à jour.`);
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
          `Compte importé dans « ${res.profile.name} » (${res.copiedFiles} fichiers copiés).`
        );
      } else {
        const created = await tauriApi.createProfile({
          name: payload.name,
          badgeColor: payload.badgeColor,
        });
        await saveEnv(created.id, true);
        setNoticeMsg(`Profil « ${created.name} » créé.`);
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
          ? `Instance déjà active (PID ${res.pid}) mise au premier plan.`
          : `Instance lancée (PID ${res.pid}).`
      );
    });

  const handleLaunchCli = (profileId: string, dir: string | null) =>
    runAction(async () => {
      await tauriApi.launchProfileCli(profileId, dir);
      setProfiles(await tauriApi.listProfiles());
      setNoticeMsg(
        dir
          ? `Claude Code (CLI) ouvert dans ${folderName(dir)}.`
          : "Claude Code (CLI) ouvert dans un terminal."
      );
    });

  const handleFocus = (profileId: string) =>
    runAction(async () => {
      await tauriApi.focusProfile(profileId);
    });

  const handleStop = (profileId: string) =>
    runAction(async () => {
      await tauriApi.stopProfile(profileId);
      setProfiles(await tauriApi.listProfiles());
      setNoticeMsg("Instance arrêtée.");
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
      setNoticeMsg("Profil supprimé.");
    });

  const handleSwitchNext = () =>
    runAction(async () => {
      const res = await tauriApi.switchToNextProfile();
      setProfiles(await tauriApi.listProfiles());
      setNoticeMsg(`Bascule effectuée (PID ${res.pid}).`);
    });

  const handleSaveSettings = (next: AppSettings) =>
    runAction(async () => {
      const saved = await tauriApi.updateSettings(next);
      setSettings(saved);
      setSettingsOpen(false);
      setNoticeMsg("Paramètres enregistrés.");
    });

  const runningCount = profiles.filter(
    (p) => p.status.state === "running"
  ).length;

  return (
    <div className="min-h-screen bg-neutral-950 text-neutral-100">
      <div className="mx-auto max-w-4xl px-5 py-6 space-y-6">
        <header className="flex flex-col gap-4 border-b border-neutral-800/80 pb-5 sm:flex-row sm:items-center sm:justify-between">
          <div className="flex items-center gap-3.5">
            <BrandMark rainbow size={44} className="shrink-0 shadow-md" />
            <div>
              <h1 className="text-lg font-semibold tracking-tight text-neutral-100">
                Claude Multi-Account Launcher
              </h1>
              <p className="text-xs text-neutral-400">
                {runningCount} actif{runningCount > 1 ? "s" : ""} sur{" "}
                {profiles.length} profil{profiles.length > 1 ? "s" : ""}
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
              Profil suivant
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={openImportModal}
              className="rounded-lg border border-neutral-700 bg-neutral-900 px-3 py-2 text-xs font-medium text-neutral-200 hover:bg-neutral-800 disabled:opacity-40 cursor-pointer"
            >
              Importer un compte
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={openCreateModal}
              className="rounded-lg bg-[#D97757] px-3.5 py-2 text-xs font-semibold text-white hover:bg-[#c56748] disabled:opacity-50 cursor-pointer"
            >
              + Nouveau profil
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={() => setSettingsOpen(true)}
              className="rounded-lg border border-neutral-800 bg-neutral-900 px-3 py-2 text-xs font-medium text-neutral-300 hover:bg-neutral-800 cursor-pointer"
            >
              Paramètres
            </button>
          </div>
        </header>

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
                  Configurer
                </button>
              )}
              <button
                type="button"
                onClick={() => setErrorMsg(null)}
                className="text-red-300 hover:text-white cursor-pointer"
              >
                Fermer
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
              Fermer
            </button>
          </div>
        )}

        <section className="space-y-3">
          {loading ? (
            <div className="rounded-xl border border-neutral-800 bg-neutral-900/40 p-8 text-center text-sm text-neutral-400">
              Chargement des profils...
            </div>
          ) : profiles.length === 0 ? (
            <div className="rounded-2xl border border-dashed border-neutral-800 bg-neutral-900/30 p-10 text-center space-y-4">
              <div className="flex justify-center">
                <BrandMark rainbow size={64} />
              </div>
              <div className="space-y-1">
                <h2 className="text-base font-medium text-neutral-200">
                  Aucun profil configuré
                </h2>
                <p className="text-xs text-neutral-400 max-w-md mx-auto">
                  Créez un profil isolé ou importez votre session Claude
                  existante pour lancer plusieurs comptes simultanément.
                </p>
              </div>
              <div className="flex items-center justify-center gap-2.5 pt-1">
                <button
                  type="button"
                  onClick={openImportModal}
                  className="rounded-lg border border-neutral-700 px-3.5 py-2 text-xs font-medium text-neutral-200 hover:bg-neutral-800 cursor-pointer"
                >
                  Importer un compte existant
                </button>
                <button
                  type="button"
                  onClick={openCreateModal}
                  className="rounded-lg bg-[#D97757] px-4 py-2 text-xs font-semibold text-white hover:bg-[#c56748] cursor-pointer"
                >
                  + Créer un profil
                </button>
              </div>
            </div>
          ) : (
            profiles.map((profile) => (
              <ProfileCard
                key={profile.id}
                profile={profile}
                isMaster={settings.masterProfileId === profile.id}
                busy={busy}
                onLaunch={handleLaunch}
                onLaunchCli={handleLaunchCli}
                onPickCliFolder={setCliChooserProfile}
                onFocus={handleFocus}
                onStop={handleStop}
                onEdit={openEditModal}
                onDelete={handleDelete}
              />
            ))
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

      <SettingsModal
        open={settingsOpen}
        settings={settings}
        appPaths={appPaths}
        profiles={profiles}
        busy={busy}
        onClose={() => setSettingsOpen(false)}
        onSave={handleSaveSettings}
        onDetectClaude={() => tauriApi.detectClaudePath()}
      />
    </div>
  );
}

export default App;

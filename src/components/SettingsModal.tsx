import { useEffect, useState, type FormEvent } from "react";
import { isMac } from "../lib/platform";
import type { AppPaths, AppSettings, Profile } from "../types/profile";

export interface SettingsModalProps {
  open: boolean;
  settings: AppSettings;
  appPaths: AppPaths | null;
  profiles: Profile[];
  busy: boolean;
  onClose: () => void;
  onSave: (next: AppSettings) => Promise<void>;
  onDetectClaude: () => Promise<string | null>;
}

export function SettingsModal({
  open,
  settings,
  appPaths,
  profiles,
  busy,
  onClose,
  onSave,
  onDetectClaude,
}: SettingsModalProps) {
  const [executablePath, setExecutablePath] = useState("");
  const [launchAtStartup, setLaunchAtStartup] = useState(false);
  const [masterProfileId, setMasterProfileId] = useState<string>("");
  const [syncClaudeMd, setSyncClaudeMd] = useState(false);
  const [syncMcpServers, setSyncMcpServers] = useState(false);
  const [syncSkillsAndCommands, setSyncSkillsAndCommands] = useState(false);
  const [detectHint, setDetectHint] = useState<string | null>(null);

  useEffect(() => {
    if (!open) return;
    setExecutablePath(settings.claudeExecutablePath ?? "");
    setLaunchAtStartup(settings.launchAtStartup);
    setMasterProfileId(settings.masterProfileId ?? "");
    setSyncClaudeMd(settings.syncOptions.syncClaudeMd);
    setSyncMcpServers(settings.syncOptions.syncMcpServers);
    setSyncSkillsAndCommands(settings.syncOptions.syncSkillsAndCommands);
    setDetectHint(null);
  }, [open, settings]);

  if (!open) return null;

  const handleAutoDetect = async () => {
    const found = await onDetectClaude();
    if (found) {
      setExecutablePath(found);
      setDetectHint(`Exécutable détecté : ${found}`);
    } else {
      setDetectHint(
        isMac
          ? "Claude.app non détecté automatiquement. Saisissez le chemin complet (ex. /Applications/Claude.app)."
          : "Aucun binaire claude.exe détecté automatiquement. Saisissez le chemin complet."
      );
    }
  };

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    const trimmedExe = executablePath.trim();
    await onSave({
      claudeExecutablePath: trimmedExe.length > 0 ? trimmedExe : null,
      launchAtStartup,
      masterProfileId: masterProfileId.length > 0 ? masterProfileId : null,
      syncOptions: {
        syncClaudeMd,
        syncMcpServers,
        syncSkillsAndCommands,
      },
    });
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-xs">
      <div className="w-full max-w-lg rounded-2xl border border-neutral-800 bg-neutral-900 p-6 shadow-2xl max-h-[90vh] overflow-y-auto">
        <div className="flex items-center justify-between pb-4 border-b border-neutral-800">
          <h2 className="text-base font-semibold text-neutral-100">
            Paramètres généraux
          </h2>
          <button
            type="button"
            onClick={onClose}
            className="rounded-lg px-2 py-1 text-xs text-neutral-400 hover:bg-neutral-800 hover:text-neutral-200 cursor-pointer"
          >
            Fermer
          </button>
        </div>

        <form onSubmit={handleSubmit} className="mt-5 space-y-5">
          <div className="space-y-2">
            <label
              htmlFor="claude-exe-path"
              className="block text-xs font-medium text-neutral-300"
            >
              Chemin de l'exécutable Claude (laisser vide pour détection auto)
            </label>
            <div className="flex gap-2">
              <input
                id="claude-exe-path"
                type="text"
                value={executablePath}
                onChange={(e) => setExecutablePath(e.target.value)}
                placeholder={
                  appPaths?.detectedClaudeExecutable ??
                  (isMac
                    ? "/Applications/Claude.app"
                    : "%LOCALAPPDATA%\\AnthropicClaude\\claude.exe")
                }
                className="flex-1 rounded-lg border border-neutral-700 bg-neutral-950 px-3 py-2 text-xs font-mono text-neutral-100 placeholder:text-neutral-500 focus:border-[#D97757] focus:outline-none"
              />
              <button
                type="button"
                disabled={busy}
                onClick={handleAutoDetect}
                className="rounded-lg border border-neutral-700 px-3 py-2 text-xs font-medium text-neutral-200 hover:bg-neutral-800 shrink-0 cursor-pointer"
              >
                Détecter
              </button>
            </div>
            {detectHint && (
              <p className="text-xs text-neutral-400">{detectHint}</p>
            )}
          </div>

          <div className="rounded-xl border border-neutral-800 bg-neutral-950/60 p-3.5">
            <label className="flex items-center justify-between gap-3 cursor-pointer">
              <div>
                <span className="block text-xs font-medium text-neutral-200">
                  {isMac
                    ? "Lancer à l'ouverture de session macOS"
                    : "Lancer au démarrage de Windows"}
                </span>
                <span className="block text-[11px] text-neutral-400">
                  {isMac
                    ? "Démarre le lanceur dans la barre des menus à l'ouverture de session"
                    : "Démarre le lanceur dans le System Tray à l'ouverture de session"}
                </span>
              </div>
              <input
                type="checkbox"
                checked={launchAtStartup}
                onChange={(e) => setLaunchAtStartup(e.target.checked)}
                className="h-4 w-4 accent-[#D97757]"
              />
            </label>
          </div>

          <div className="rounded-xl border border-neutral-800 bg-neutral-950/60 p-4 space-y-3">
            <div>
              <h3 className="text-xs font-semibold text-neutral-200">
                Partage de configuration entre profils
              </h3>
              <p className="text-[11px] text-neutral-400">
                Synchronise uniquement les éléments non sensibles depuis un
                profil maître sans jamais partager les jetons OAuth ou cookies.
              </p>
            </div>

            <div className="space-y-1.5">
              <label
                htmlFor="master-profile"
                className="block text-xs font-medium text-neutral-300"
              >
                Profil maître
              </label>
              <select
                id="master-profile"
                value={masterProfileId}
                onChange={(e) => setMasterProfileId(e.target.value)}
                className="w-full rounded-lg border border-neutral-700 bg-neutral-950 px-3 py-2 text-xs text-neutral-100 focus:border-[#D97757] focus:outline-none"
              >
                <option value="">Aucun (profils indépendants)</option>
                {profiles.map((p) => (
                  <option key={p.id} value={p.id}>
                    {p.name} ({p.id})
                  </option>
                ))}
              </select>
            </div>

            <div className="space-y-2 pt-1 text-xs text-neutral-300">
              <label className="flex items-center gap-2 cursor-pointer">
                <input
                  type="checkbox"
                  checked={syncClaudeMd}
                  onChange={(e) => setSyncClaudeMd(e.target.checked)}
                  className="accent-[#D97757]"
                />
                Synchroniser CLAUDE.md
              </label>
              <label className="flex items-center gap-2 cursor-pointer">
                <input
                  type="checkbox"
                  checked={syncMcpServers}
                  onChange={(e) => setSyncMcpServers(e.target.checked)}
                  className="accent-[#D97757]"
                />
                Synchroniser les serveurs MCP (section mcpServers uniquement)
              </label>
              <label className="flex items-center gap-2 cursor-pointer">
                <input
                  type="checkbox"
                  checked={syncSkillsAndCommands}
                  onChange={(e) => setSyncSkillsAndCommands(e.target.checked)}
                  className="accent-[#D97757]"
                />
                Synchroniser les dossiers skills/ et commands/
              </label>
            </div>
          </div>

          {appPaths && (
            <div className="rounded-xl border border-neutral-800/80 bg-neutral-950/40 p-3 text-[11px] text-neutral-400 space-y-1 font-mono">
              <p className="truncate" title={appPaths.configFile}>
                Config : {appPaths.configFile}
              </p>
              <p className="truncate" title={appPaths.profilesDir}>
                Profils : {appPaths.profilesDir}
              </p>
            </div>
          )}

          <div className="flex items-center justify-end gap-2 pt-2">
            <button
              type="button"
              onClick={onClose}
              className="rounded-lg px-3.5 py-2 text-xs font-medium text-neutral-300 hover:bg-neutral-800 cursor-pointer"
            >
              Annuler
            </button>
            <button
              type="submit"
              disabled={busy}
              className="rounded-lg bg-[#D97757] px-4 py-2 text-xs font-semibold text-white hover:bg-[#c56748] disabled:opacity-50 cursor-pointer"
            >
              {busy ? "Enregistrement..." : "Enregistrer"}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}

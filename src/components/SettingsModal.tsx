import { useEffect, useState, type FormEvent } from "react";
import { isMac } from "../lib/platform";
import { LANGUAGES, normalizeLanguage, setLanguage, useT } from "../i18n";
import type { AppPaths, AppSettings, CliPathStatus, Profile } from "../types/profile";
import type { UpdateInfo } from "../lib/updates";
import { tauriApi } from "../lib/tauriApi";
import { applyAppearance } from "../lib/appearance";
import { checkForUpdate } from "../lib/updates";

export interface SettingsModalProps {
  open: boolean;
  settings: AppSettings;
  appPaths: AppPaths | null;
  profiles: Profile[];
  busy: boolean;
  onClose: () => void;
  onSave: (next: AppSettings) => Promise<void>;
  onDetectClaude: () => Promise<string | null>;
  onUpdateFound: (update: UpdateInfo) => void;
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
  onUpdateFound,
}: SettingsModalProps) {
  const t = useT();
  const [language, setLanguageChoice] = useState("en");
  const [executablePath, setExecutablePath] = useState("");
  const [launchAtStartup, setLaunchAtStartup] = useState(false);
  const [masterProfileId, setMasterProfileId] = useState<string>("");
  const [syncClaudeMd, setSyncClaudeMd] = useState(false);
  const [syncMcpServers, setSyncMcpServers] = useState(false);
  const [syncSkillsAndCommands, setSyncSkillsAndCommands] = useState(false);
  const [detectHint, setDetectHint] = useState<string | null>(null);
  const [windowBlur, setWindowBlur] = useState(settings.windowBlur);
  const [windowOpacity, setWindowOpacity] = useState(settings.windowOpacity);
  const [checkUpdates, setCheckUpdates] = useState(settings.checkUpdates);
  const [liveUsage, setLiveUsage] = useState(settings.liveUsage);
  const [updateStatus, setUpdateStatus] = useState<string | null>(null);
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [cliStatus, setCliStatus] = useState<CliPathStatus | null>(null);
  const [cliBusy, setCliBusy] = useState(false);
  const [cliError, setCliError] = useState<string | null>(null);

  useEffect(() => {
    if (!open) return;
    setCliError(null);
    tauriApi
      .getCliCommandStatus()
      .then(setCliStatus)
      .catch(() => setCliStatus(null));
  }, [open]);

  useEffect(() => {
    if (!open) return;
    setExecutablePath(settings.claudeExecutablePath ?? "");
    setLanguageChoice(normalizeLanguage(settings.language));
    setLaunchAtStartup(settings.launchAtStartup);
    setMasterProfileId(settings.masterProfileId ?? "");
    setSyncClaudeMd(settings.syncOptions.syncClaudeMd);
    setSyncMcpServers(settings.syncOptions.syncMcpServers);
    setSyncSkillsAndCommands(settings.syncOptions.syncSkillsAndCommands);
    setDetectHint(null);
    setWindowBlur(settings.windowBlur);
    setWindowOpacity(settings.windowOpacity);
    setCheckUpdates(settings.checkUpdates);
    setLiveUsage(settings.liveUsage);
    setUpdateStatus(null);
  }, [open, settings]);

  if (!open) return null;

  const handleClose = () => {
    setLanguage(settings.language);
    applyAppearance(settings.windowBlur, settings.windowOpacity);
    onClose();
  };

  // Applied at once (not on Save): it edits the user PATH, not the settings.
  const handleCliToggle = async () => {
    if (!cliStatus) return;
    setCliBusy(true);
    setCliError(null);
    try {
      setCliStatus(
        cliStatus.installed
          ? await tauriApi.uninstallCliCommand()
          : await tauriApi.installCliCommand()
      );
    } catch (err) {
      setCliError(t("settings.cliError", { error: String(err) }));
    } finally {
      setCliBusy(false);
    }
  };

  const handleCheckNow = async () => {
    setCheckingUpdate(true);
    setUpdateStatus(null);
    try {
      const { current, update } = await checkForUpdate();
      setUpdateStatus(
        update
          ? t("settings.updateFound", { version: update.version })
          : t("settings.upToDate", { version: current })
      );
      if (update) onUpdateFound(update);
    } catch {
      setUpdateStatus(t("settings.updateError"));
    } finally {
      setCheckingUpdate(false);
    }
  };

  const handleAutoDetect = async () => {
    const found = await onDetectClaude();
    if (found) {
      setExecutablePath(found);
      setDetectHint(t("settings.detected", { path: found }));
    } else {
      setDetectHint(
        isMac
          ? t("settings.notDetectedMac")
          : t("settings.notDetectedWin")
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
      language,
      windowBlur,
      windowOpacity,
      checkUpdates,
      liveUsage,
    });
  };

  return (
    <div
      className="modal-overlay fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-xs"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) handleClose();
      }}
    >
      <div className="w-full max-w-lg rounded-2xl border border-neutral-800 bg-neutral-900 p-6 shadow-2xl max-h-[90vh] overflow-y-auto">
        <div className="flex items-center justify-between pb-4 border-b border-neutral-800">
          <h2 className="text-base font-semibold text-neutral-100">
            {t("settings.title")}
          </h2>
          <button
            type="button"
            onClick={handleClose}
            className="rounded-lg px-2 py-1 text-xs text-neutral-400 hover:bg-neutral-800 hover:text-neutral-200 cursor-pointer"
          >
            {t("common.close")}
          </button>
        </div>

        <form onSubmit={handleSubmit} className="mt-5 space-y-5">
          <div className="space-y-2">
            <label
              htmlFor="ui-language"
              className="block text-xs font-medium text-neutral-300"
            >
              {t("settings.language")}
            </label>
            <div className="relative">
              <svg
                viewBox="0 0 24 24"
                aria-hidden="true"
                className="pointer-events-none absolute start-3 top-1/2 h-4 w-4 -translate-y-1/2 text-neutral-400"
              >
                <g fill="none" stroke="currentColor" strokeWidth="1.6">
                  <circle cx="12" cy="12" r="9" />
                  <path d="M3 12h18M12 3c2.5 2.7 3.8 5.7 3.8 9s-1.3 6.3-3.8 9c-2.5-2.7-3.8-5.7-3.8-9S9.5 5.7 12 3z" />
                </g>
              </svg>
              <select
                id="ui-language"
                value={language}
                onChange={(e) => {
                  // Live preview; saved with the form, reverted on cancel.
                  setLanguageChoice(e.target.value);
                  setLanguage(e.target.value);
                }}
                className="w-full appearance-none rounded-lg border border-neutral-700/80 bg-neutral-950/60 py-2.5 ps-9 pe-9 text-sm text-neutral-100 shadow-inner shadow-black/20 transition-colors hover:border-neutral-500 focus:border-[#D97757] focus:outline-none focus:ring-2 focus:ring-[#D97757]/25 cursor-pointer"
              >
                {LANGUAGES.map((l) => (
                  <option key={l.code} value={l.code} lang={l.code}>
                    {l.name}
                  </option>
                ))}
              </select>
              <svg
                viewBox="0 0 16 16"
                aria-hidden="true"
                className="pointer-events-none absolute end-3 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-neutral-400"
              >
                <path
                  d="M4 6l4 4 4-4"
                  fill="none"
                  stroke="currentColor"
                  strokeWidth="1.6"
                  strokeLinecap="round"
                  strokeLinejoin="round"
                />
              </svg>
            </div>
          </div>

          <div className="space-y-2">
            <label
              htmlFor="claude-exe-path"
              className="block text-xs font-medium text-neutral-300"
            >
              {t("settings.exePath")}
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
                {t("settings.detect")}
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
                  {isMac ? t("settings.startupMac") : t("settings.startupWin")}
                </span>
                <span className="block text-[11px] text-neutral-400">
                  {isMac ? t("settings.startupHintMac") : t("settings.startupHintWin")}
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

          <div className="rounded-xl border border-neutral-800 bg-neutral-950/60 p-3.5">
            <label className="flex items-center justify-between gap-3 cursor-pointer">
              <div>
                <span className="block text-xs font-medium text-neutral-200">
                  {t("settings.liveUsage")}
                </span>
                <span className="block text-[11px] text-neutral-400">
                  {t("settings.liveUsageHint")}
                </span>
              </div>
              <input
                type="checkbox"
                checked={liveUsage}
                onChange={(e) => setLiveUsage(e.target.checked)}
                className="h-4 w-4 shrink-0 accent-[#D97757]"
              />
            </label>
          </div>

          <div className="space-y-2.5 rounded-xl border border-neutral-800 bg-neutral-950/60 p-3.5">
            <label className="flex items-center justify-between gap-3 cursor-pointer">
              <div>
                <span className="block text-xs font-medium text-neutral-200">
                  {t("settings.checkUpdates")}
                </span>
                <span className="block text-[11px] text-neutral-400">
                  {t("settings.checkUpdatesHint")}
                </span>
              </div>
              <input
                type="checkbox"
                checked={checkUpdates}
                onChange={(e) => setCheckUpdates(e.target.checked)}
                className="h-4 w-4 accent-[#D97757]"
              />
            </label>
            <div className="flex items-center gap-3">
              <button
                type="button"
                disabled={checkingUpdate}
                onClick={handleCheckNow}
                className="rounded-lg border border-neutral-700 px-3 py-1.5 text-xs font-medium text-neutral-200 hover:bg-neutral-800 disabled:opacity-50 shrink-0 cursor-pointer"
              >
                {checkingUpdate ? t("settings.checking") : t("settings.checkNow")}
              </button>
              {updateStatus && (
                <span className="text-[11px] text-neutral-400">{updateStatus}</span>
              )}
            </div>
          </div>

          {cliStatus && (
            <div className="space-y-2.5 rounded-xl border border-neutral-800 bg-neutral-950/60 p-3.5">
              <div>
                <span className="block text-xs font-medium text-neutral-200">
                  {t("settings.cliTitle")}
                </span>
                <span className="block text-[11px] text-neutral-400">
                  {t("settings.cliHint")}
                </span>
              </div>
              {cliStatus.managedBySystem ? (
                <p className="text-[11px] text-neutral-400">{t("settings.cliInstalled")}</p>
              ) : cliStatus.binary ? (
                <div className="flex items-center gap-3">
                  <button
                    type="button"
                    disabled={cliBusy}
                    onClick={handleCliToggle}
                    className="rounded-lg border border-neutral-700 px-3 py-1.5 text-xs font-medium text-neutral-200 hover:bg-neutral-800 disabled:opacity-50 shrink-0 cursor-pointer"
                  >
                    {cliStatus.installed ? t("settings.cliRemove") : t("settings.cliAdd")}
                  </button>
                  <span className="text-[11px] text-neutral-400">
                    {cliStatus.installed
                      ? t("settings.cliInstalled")
                      : t("settings.cliNotInstalled")}
                  </span>
                </div>
              ) : (
                <p className="text-[11px] text-neutral-400">{t("settings.cliMissing")}</p>
              )}
              {cliStatus.installed && cliStatus.pathDirMissingFromPath && cliStatus.pathDir && (
                <p className="text-[11px] text-amber-400">
                  {t("settings.cliLocalBinHint", { path: cliStatus.pathDir })}
                </p>
              )}
              {cliError && <p className="text-[11px] text-red-400">{cliError}</p>}
            </div>
          )}

          <div className="rounded-xl border border-neutral-800 bg-neutral-950/60 p-4 space-y-3">
            <div>
              <h3 className="text-xs font-semibold text-neutral-200">
                {t("settings.syncTitle")}
              </h3>
              <p className="text-[11px] text-neutral-400">
                {t("settings.syncBody")}
              </p>
            </div>

            <div className="space-y-1.5">
              <label
                htmlFor="master-profile"
                className="block text-xs font-medium text-neutral-300"
              >
                {t("settings.masterProfile")}
              </label>
              <select
                id="master-profile"
                value={masterProfileId}
                onChange={(e) => setMasterProfileId(e.target.value)}
                className="select-field w-full rounded-lg border border-neutral-700/80 bg-neutral-950/60 px-3 py-2.5 text-sm text-neutral-100 transition-colors focus:border-[#D97757] focus:outline-none focus:ring-2 focus:ring-[#D97757]/25"
              >
                <option value="">{t("settings.masterNone")}</option>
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
                {t("settings.syncClaudeMd")}
              </label>
              <label className="flex items-center gap-2 cursor-pointer">
                <input
                  type="checkbox"
                  checked={syncMcpServers}
                  onChange={(e) => setSyncMcpServers(e.target.checked)}
                  className="accent-[#D97757]"
                />
                {t("settings.syncMcp")}
              </label>
              <label className="flex items-center gap-2 cursor-pointer">
                <input
                  type="checkbox"
                  checked={syncSkillsAndCommands}
                  onChange={(e) => setSyncSkillsAndCommands(e.target.checked)}
                  className="accent-[#D97757]"
                />
                {t("settings.syncSkills")}
              </label>
            </div>
          </div>

          <div className="space-y-3 rounded-xl border border-neutral-800 bg-neutral-950/40 p-4">
            <div className="text-xs font-medium text-neutral-300">
              {t("settings.appearance")}
            </div>
            {isMac && (
              <label className="block space-y-1.5">
                <span className="flex items-center justify-between text-xs text-neutral-400">
                  <span>{t("settings.blur")}</span>
                  <span className="font-mono text-neutral-100">{windowBlur} px</span>
                </span>
                <input
                  type="range"
                  min={0}
                  max={60}
                  value={windowBlur}
                  onChange={(e) => {
                    const next = Number(e.target.value);
                    setWindowBlur(next);
                    applyAppearance(next, windowOpacity);
                  }}
                  className="w-full accent-[#D97757] cursor-pointer"
                />
              </label>
            )}
            <label className="block space-y-1.5">
              <span className="flex items-center justify-between text-xs text-neutral-400">
                <span>{t("settings.opacity")}</span>
                <span className="font-mono text-neutral-100">{windowOpacity} %</span>
              </span>
              <input
                type="range"
                min={20}
                max={100}
                value={windowOpacity}
                onChange={(e) => {
                  const next = Number(e.target.value);
                  setWindowOpacity(next);
                  applyAppearance(windowBlur, next);
                }}
                className="w-full accent-[#D97757] cursor-pointer"
              />
            </label>
          </div>

          {appPaths && (
            <div className="rounded-xl border border-neutral-800/80 bg-neutral-950/40 p-3 text-[11px] text-neutral-400 space-y-1 font-mono">
              <p className="truncate" data-tip={appPaths.configFile}>
                {t("settings.configPath", { path: appPaths.configFile })}
              </p>
              <p className="truncate" data-tip={appPaths.profilesDir}>
                {t("settings.profilesPath", { path: appPaths.profilesDir })}
              </p>
            </div>
          )}

          <div className="flex items-center justify-end gap-2 pt-2">
            <button
              type="button"
              onClick={handleClose}
              className="rounded-lg px-3.5 py-2 text-xs font-medium text-neutral-300 hover:bg-neutral-800 cursor-pointer"
            >
              {t("common.cancel")}
            </button>
            <button
              type="submit"
              disabled={busy}
              className="rounded-lg bg-[#D97757] px-4 py-2 text-xs font-semibold text-white hover:bg-[#c56748] disabled:opacity-50 cursor-pointer"
            >
              {busy ? t("common.saving") : t("common.save")}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}

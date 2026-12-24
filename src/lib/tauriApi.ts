import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AppPaths,
  AppSettings,
  CliPathStatus,
  ConversationSummary,
  CopyConversationReport,
  DefaultInstall,
  CreateProfileInput,
  ExistingSessionInfo,
  ImportResult,
  ImportSources,
  LaunchResult,
  Profile,
  ProfileStatus,
  SourceInspection,
  SourceKind,
  SyncReport,
  UpdateProfileInput,
} from "../types/profile";

export const tauriApi = {
  getAppPaths: () => invoke<AppPaths>("get_app_paths"),
  listProfiles: () => invoke<Profile[]>("list_profiles"),
  createProfile: (input: CreateProfileInput) =>
    invoke<Profile>("create_profile", { input }),
  updateProfile: (input: UpdateProfileInput) =>
    invoke<Profile>("update_profile", { input }),
  deleteProfile: (id: string, deleteFiles: boolean) =>
    invoke<void>("delete_profile", { id, deleteFiles }),
  getSettings: () => invoke<AppSettings>("get_settings"),
  updateSettings: (settings: AppSettings) =>
    invoke<AppSettings>("update_settings", { settings }),
  detectClaudePath: () => invoke<string | null>("detect_claude_path"),
  getDefaultInstall: () => invoke<DefaultInstall | null>("get_default_install"),
  stopDefaultInstall: () => invoke<void>("stop_default_install"),
  launchDefaultInstall: () => invoke<void>("launch_default_install"),
  detectExistingSessionInfo: () =>
    invoke<ExistingSessionInfo>("detect_existing_session_info"),
  importExistingAccount: (
    input: CreateProfileInput,
    sources?: ImportSources | null
  ) =>
    invoke<ImportResult>("import_existing_account", {
      input,
      sources: sources ?? null,
    }),
  inspectImportSource: (path: string, kind: SourceKind) =>
    invoke<SourceInspection>("inspect_import_source", { path, kind }),
  closeClaudeUsingFolder: (path: string) =>
    invoke<number>("close_claude_using_folder", { path }),
  showMainWindow: () => invoke<void>("show_main_window"),
  hideTrayPopup: () => invoke<void>("hide_tray_popup"),
  resizeTrayPopup: (height: number) =>
    invoke<void>("resize_tray_popup", { height }),
  quitApp: () => invoke<void>("quit_app"),
  launchProfileCli: (profileId: string, cwd?: string | null) =>
    invoke<void>("launch_profile_cli", { profileId, cwd: cwd ?? null }),
  updateProfileEnv: (
    profileId: string,
    envVars: Record<string, string>,
    applyToDesktop: boolean
  ) =>
    invoke<Profile>("update_profile_env", { profileId, envVars, applyToDesktop }),
  launchProfile: (profileId: string) =>
    invoke<LaunchResult>("launch_profile", { profileId }),
  applyProfileUpdate: (profileId: string) =>
    invoke<string>("apply_profile_update", { profileId }),
  stopProfile: (profileId: string) =>
    invoke<ProfileStatus>("stop_profile", { profileId }),
  focusProfile: (profileId: string) =>
    invoke<boolean>("focus_profile", { profileId }),
  switchToNextProfile: () => invoke<LaunchResult>("switch_to_next_profile"),
  syncProfilesConfig: () => invoke<SyncReport>("sync_profiles_config"),
  getCliCommandStatus: () => invoke<CliPathStatus>("get_cli_command_status"),
  installCliCommand: () => invoke<CliPathStatus>("install_cli_command"),
  uninstallCliCommand: () => invoke<CliPathStatus>("uninstall_cli_command"),
  listConversations: (profileId: string) =>
    invoke<ConversationSummary[]>("list_conversations", { profileId }),
  copyConversation: (
    sourceProfileId: string,
    conversationKey: string,
    targetProfileIds: string[]
  ) =>
    invoke<CopyConversationReport>("copy_conversation", {
      sourceProfileId,
      conversationKey,
      targetProfileIds,
    }),
  onProfilesStatusChanged: (handler: () => void): Promise<UnlistenFn> =>
    listen("profiles-status-changed", () => handler()),
  onSettingsChanged: (handler: (settings: AppSettings) => void): Promise<UnlistenFn> =>
    listen<AppSettings>("settings-changed", (event) => handler(event.payload)),
  onTrayError: (handler: (message: string) => void): Promise<UnlistenFn> =>
    listen<string>("tray-error", (event) => handler(event.payload)),
};

export type ProfileStatus =
  | { state: "stopped" }
  | { state: "running"; pid: number };

export interface Profile {
  id: string;
  name: string;
  badgeColor: string;
  appDataDir: string;
  claudeConfigDir: string;
  status: ProfileStatus;
  cliRunning: boolean;
  /** Version of the Claude Desktop bundle the running instance comes from. */
  desktopVersion?: string | null;
  /** Newer Claude version downloaded but not installed yet (macOS). */
  pendingUpdate?: string | null;
  usage: PlanUsage | null;
  /** Account signed in to Claude Desktop, read from its local cache. */
  desktopAccount: AccountInfo | null;
  /** Account the Claude Code CLI is logged in with. */
  cliAccount: AccountInfo | null;
  cliRecentDirs: string[];
  envVars: Record<string, string>;
  envApplyToDesktop: boolean;
}

export interface AccountInfo {
  email: string;
  organizationName?: string | null;
}

export interface PlanUsage {
  /** Percent used in the rolling 5-hour window. */
  fiveHour: number;
  /** Percent used in the 7-day window. */
  sevenDay: number;
  sampledAtMs: number;
  /** True when measured by the live API, false when read from Desktop's file. */
  live: boolean;
  fiveHourResetsAtMs: number | null;
  sevenDayResetsAtMs: number | null;
}

export interface SyncSettings {
  syncClaudeMd: boolean;
  syncMcpServers: boolean;
  syncSkillsAndCommands: boolean;
}

export interface AppSettings {
  claudeExecutablePath: string | null;
  launchAtStartup: boolean;
  masterProfileId: string | null;
  syncOptions: SyncSettings;
  /** UI language code (see src/i18n). */
  language: string;
  /** Desktop blur behind the main window, in points (macOS). */
  windowBlur: number;
  /** Main window background opacity, in percent. */
  windowOpacity: number;
  /** Check GitHub releases for a newer version at startup and every 24 h. */
  checkUpdates: boolean;
  /** Opt-in: live plan usage from Anthropic's API with each profile's CLI token. */
  liveUsage: boolean;
  /** Theme of the `claude-launcher` terminal menu, chosen there (kept when omitted). */
  cliTheme?: string | null;
  /** Usage bar style of the terminal menu, chosen there (kept when omitted). */
  cliBars?: string | null;
  /** The user removed the terminal command: the app does not add it back (kept when omitted). */
  cliCommandOptOut?: boolean;
}

export interface AppPaths {
  baseDir: string;
  configFile: string;
  profilesDir: string;
  detectedClaudeExecutable: string | null;
}

/** Where the `claude-launcher` terminal command stands (see cli_path.rs). */
export interface CliPathStatus {
  binary: string | null;
  installed: boolean;
  pathDir: string | null;
  pathDirMissingFromPath: boolean;
  /** Installed in /usr/bin by a Linux package: nothing to add or remove. */
  managedBySystem: boolean;
}

export interface CreateProfileInput {
  name: string;
  badgeColor?: string;
}

export interface UpdateProfileInput {
  id: string;
  name?: string;
  badgeColor?: string;
}

export interface LaunchResult {
  profileId: string;
  pid: number;
  executablePath: string;
  alreadyRunning: boolean;
}

/** The default Claude installation, outside the launcher's profiles. */
export interface DefaultInstall {
  pid: number | null;
  cliRunning: boolean;
  desktopAccount: AccountInfo | null;
  usage: PlanUsage | null;
}

export interface ExistingSessionInfo {
  appDataClaudeDir: string | null;
  claudeCodeDir: string | null;
}

export interface ImportSources {
  appDataClaudeDir: string | null;
  claudeCodeDir: string | null;
}

export interface ImportResult {
  profile: Profile;
  importedAppData: boolean;
  importedClaudeConfig: boolean;
  copiedFiles: number;
}

export interface SyncReport {
  masterProfileId: string;
  targetProfilesSynced: number;
  claudeMdCopied: number;
  mcpFilesUpdated: number;
  skillAndCommandFilesCopied: number;
}

export interface ConversationSummary {
  key: string;
  kind: "desktop" | "cli";
  title: string;
  cwd: string | null;
  lastActivityMs: number;
  archived: boolean;
  /** Key of the listed session this one was started from. */
  parentKey: string | null;
}

export interface CopyConversationReport {
  copied: string[];
  restartNeeded: string[];
  cliOnly: string[];
  failed: [string, string][];
}

export type SourceKind = "claudeDesktop" | "claudeCode";
export type CheckLevel = "ok" | "warning" | "error";

export interface CheckItem {
  label: string;
  /** Translation key (`importCheck.<key>`) when the label is words, not a file name. */
  labelKey?: string;
  found: boolean;
  required: boolean;
}

export interface SourceInspection {
  kind: SourceKind;
  path: string;
  level: CheckLevel;
  /** Verdict code, translated as `importCheck.<summary>`. */
  summary: string;
  items: CheckItem[];
  suggestion: string | null;
  sessionUpdatedAtMs: number | null;
  inUse: boolean;
}

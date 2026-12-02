// Source dictionary. Every other language must define every key below
// (enforced by the `Messages` type). Plural keys use `_one` / `_other`
// suffixes; other languages may add `_zero`, `_two`, `_few` or `_many`
// (Intl.PluralRules categories).

export const en = {
  "common.close": "Close",
  "window.minimize": "Minimize",
  "window.maximize": "Maximize",
  "common.cancel": "Cancel",
  "common.save": "Save",
  "common.saving": "Saving...",
  "common.processing": "Processing...",
  "common.browse": "Browse...",
  "common.confirm": "Confirm",
  "common.remove": "Remove",
  "common.add": "Add",

  "app.summary_one": "{count} profile · {running} running",
  "app.summary_other": "{count} profiles · {running} running",
  "app.nextProfile": "Next profile",
  "app.importAccount": "Import account",
  "app.newProfile": "+ New profile",
  "app.settings": "Settings",
  "app.configure": "Configure",
  "app.loading": "Loading profiles...",
  "app.emptyTitle": "No profiles yet",
  "app.emptyBody":
    "Create an isolated profile or import your existing Claude session to run several accounts at once.",
  "app.importExisting": "Import an existing account",
  "app.createProfile": "+ Create a profile",

  "notice.profileUpdated": "Profile “{name}” updated.",
  "notice.accountImported_one": "Account imported into “{name}” ({count} file copied).",
  "notice.accountImported_other": "Account imported into “{name}” ({count} files copied).",
  "notice.profileCreated": "Profile “{name}” created.",
  "notice.alreadyRunning": "Instance already running (PID {pid}), brought to the front.",
  "notice.launched": "Instance launched (PID {pid}).",
  "notice.cliOpenedIn": "Claude Code (CLI) opened in {folder}.",
  "notice.cliOpened": "Claude Code (CLI) opened in a terminal.",
  "notice.stopped": "Instance stopped.",
  "notice.deleted": "Profile deleted.",
  "notice.switched": "Switched profile (PID {pid}).",
  "notice.settingsSaved": "Settings saved.",

  "settings.title": "General settings",
  "settings.language": "Language",
  "settings.appearance": "Appearance",
  "settings.blur": "Background blur",
  "settings.opacity": "Background opacity",
  "settings.exePath": "Claude executable path (leave empty to auto-detect)",
  "settings.detect": "Detect",
  "settings.detected": "Executable detected: {path}",
  "settings.notDetectedMac":
    "Claude.app was not detected automatically. Enter the full path (e.g. /Applications/Claude.app).",
  "settings.notDetectedWin": "No claude.exe was detected automatically. Enter the full path.",
  "settings.startupMac": "Launch at macOS login",
  "settings.startupWin": "Launch at Windows startup",
  "settings.startupHintMac": "Starts the launcher in the menu bar when you log in",
  "settings.startupHintWin": "Starts the launcher in the system tray when you log in",
  "settings.syncTitle": "Share configuration between profiles",
  "settings.syncBody":
    "Syncs only non-sensitive items from a master profile. OAuth tokens and cookies are never shared.",
  "settings.masterProfile": "Master profile",
  "settings.masterNone": "None (independent profiles)",
  "settings.syncClaudeMd": "Sync CLAUDE.md",
  "settings.syncMcp": "Sync MCP servers (mcpServers section only)",
  "settings.syncSkills": "Sync the skills/ and commands/ folders",
  "settings.configPath": "Config: {path}",
  "settings.profilesPath": "Profiles: {path}",

  "status.open": "Open",
  "status.openPid": "Open (PID {pid})",
  "status.closed": "Closed",
  "status.cliOpen": "CLI open",

  "action.show": "Show",
  "action.launch": "Launch",
  "action.stop": "Stop",
  "action.edit": "Edit",
  "action.delete": "Delete",

  "tray.noneOpen": "No profile open",
  "tray.open_one": "{count} profile open",
  "tray.open_other": "{count} profiles open",
  "tray.empty": "No profiles. Open the manager to create one.",
  "tray.manager": "Manager",
  "tray.quit": "Quit",

  "profile.master": "Master profile",
  "profile.stopBeforeDelete": "Stop the instance before deleting this profile",
  "profile.deleteThis": "Delete this profile",
  "profile.confirmDelete": "Delete “{name}”?",
  "profile.deleteFiles": "Also delete the isolated folders on disk",
  "profile.defaultImportName": "Main account",
  "profile.editTitle": "Edit profile",
  "profile.importTitle": "Import an existing account",
  "profile.createTitle": "New isolated profile",
  "profile.submitImport": "Import and create",
  "profile.submitCreate": "Create profile",
  "profile.errName": "Please enter a profile name.",
  "profile.errColor": "Invalid color (expected format: #RRGGBB).",
  "profile.errNoSource": "Choose at least one source folder to import.",
  "profile.errBadSource":
    "A source folder does not have the expected structure. Fix it or clear the field.",
  "profile.preview": "Profile preview",
  "profile.name": "Profile name",
  "profile.namePlaceholder": "e.g. Pro 1, Work, Personal",
  "profile.color": "Identification color",
  "profile.sourcesTitle": "Source folders to import",
  "profile.desktopLabel": "Claude Desktop (data folder)",
  "profile.desktopHintMac":
    "The folder that contains Local State, Local Storage and Network/Cookies. E.g. ~/Library/Application Support/Claude.",
  "profile.desktopHintWin":
    "The folder that contains Local State, Local Storage and Network\\Cookies. E.g. %LOCALAPPDATA%\\Claude-Data\\claude_xxx or your own folder.",
  "profile.codeLabel": "Claude Code in a terminal (optional)",
  "profile.codeHint":
    "Only if you use the claude CLI with this account. Claude Code inside the Desktop app already uses the folder above. Leave empty otherwise.",
  "profile.useCliDir": "Use {path} (this computer's CLI)",
  "profile.noSource": "No source folder. Choose at least one with Browse.",
  "profile.sourcesNote":
    "Fields are pre-filled with the detected folders. Heavy caches and vm_bundles are skipped during the copy.",

  "color.terracotta": "Terracotta",
  "color.bleu": "Blue",
  "color.emeraude": "Emerald",
  "color.violet": "Violet",
  "color.ambre": "Amber",
  "color.ardoise": "Slate",

  "cli.dialogTitle": "Project folder for Claude Code",
  "cli.title": "Launch CLI",
  "cli.folder": "Project folder",
  "cli.placeholderWin": "C:\\path\\to\\my-project",
  "cli.placeholderMac": "~/path/to/my-project",
  "cli.recent": "Recent",
  "cli.trustNote": "Claude Code asks once whether you trust the folder, then remembers.",
  "cli.submit": "Launch CLI",

  "launch.moreOptions": "More launch options",
  "launch.desktop": "Launch the Desktop app",
  "launch.cliInFolder": "Launch CLI in a folder...",
  "launch.cliInFolderHint": "Claude Code in a terminal",
  "launch.cliRecent": "Launch CLI",
  "launch.cliHome": "Launch CLI (home folder)",
  "launch.cliHomeHint": "Claude Code asks for trust there every time",

  "usage.unknown": "Usage unknown (launch Claude once)",
  "usage.fiveHourShort": "5h",
  "usage.sevenDayShort": "7d",
  "usage.fiveHourDetail": "5-hour window: {pct}% used",
  "usage.staleSuffix": " (old reading, probably reset)",
  "usage.weekDetail": "Week (7 days): {pct}% used",
  "usage.sampled": "Recorded by Claude Desktop on {date} ({age})",

  "env.title": "Advanced: environment variables",
  "env.count_one": "{count} variable set for this profile",
  "env.count_other": "{count} variables set for this profile",
  "env.subtitle": "Claude Code settings specific to this profile",
  "env.applyDesktop": "Also apply to the Desktop app",
  "env.applyDesktopHint":
    "By default these variables only apply to the CLI. Takes effect on next launch.",
  "env.search": "Search variables (e.g. telemetry, proxy, model)",
  "env.descriptionsNote": "Variable descriptions are shown in English, as in the official documentation.",
  "env.secretWarning": "Keys and tokens are stored in plain text in profiles.json on this computer.",
  "env.noneSet": "No variables set. Pick a category or search.",
  "env.noMatch": "No matching variable.",
  "env.showMore_one": "Show more ({count} left)",
  "env.showMore_other": "Show more ({count} left)",
  "env.customTitle": "Custom variable",
  "env.customHint": "For a variable that is not in the list.",
  "env.namePlaceholder": "VARIABLE_NAME",
  "env.valuePlaceholder": "Value",
  "env.default": "Default: {value}",
  "env.unset": "Not set",
  "env.on": "On",
  "env.off": "Off",
  "env.reset": "Reset",
  "env.resetVar": "Reset {name}",
  "env.tabSet": "Set",
  "env.type.boolean": "toggle",
  "env.type.number": "number",
  "env.type.enum": "choice",
  "env.type.string": "text",
  "env.type.secret": "secret",
  "env.cat.auth": "Authentication & providers",
  "env.cat.models": "Models & reasoning",
  "env.cat.disable": "Disable features",
  "env.cat.network": "Network, proxy & timeouts",
  "env.cat.cache": "Prompt caching",
  "env.cat.mcp": "MCP servers",
  "env.cat.telemetry": "Telemetry & tracing",
  "env.cat.other": "Other settings",

  "import.confirmClose":
    "Force-close the Claude that is using this folder?\n\n{path}\n\nConversations in progress in that instance will be interrupted. If it is the Claude you are using right now, it will close too.",
  "import.noFolder": "No folder (skipped)",
  "import.clear": "Do not import this folder",
  "import.checking": "Checking...",
  "import.sessionUpdated": "Session updated {date}",
  "import.requiredItem": "Required to carry over the session",
  "import.hintItem": "Structure hint",
  "import.closing": "Closing...",
  "import.closeClaude": "Close this Claude",
  "import.recheck": "Recheck",
  "import.useFolder": "Use this folder",

  "importCheck.notFound": "This folder does not exist.",
  "importCheck.desktopInUse":
    "Valid folder, but Claude is open on it: quit it (including from the notification area / menu bar), then click Recheck.",
  "importCheck.desktopOk": "Valid Claude Desktop folder: a session is present.",
  "importCheck.desktopLooksLikeCode":
    "This folder looks like a Claude Code folder (~/.claude), not Claude Desktop.",
  "importCheck.desktopMoved": "This folder is empty: Claude moved its data elsewhere.",
  "importCheck.desktopNoSession":
    "Claude Desktop folder recognized, but no signed-in session (cookies missing).",
  "importCheck.desktopUnknown": "This folder does not look like a Claude Desktop data folder.",
  "importCheck.codeOk": "Valid Claude Code folder: credentials present.",
  "importCheck.codeKeychain":
    "Credentials are stored in the macOS Keychain: sign in again in the profile (/login). Settings will be imported.",
  "importCheck.codeNoKeychain":
    "Claude Code folder recognized, with no credentials in the macOS Keychain: sign in again in the profile (/login).",
  "importCheck.codeLooksLikeDesktop":
    "This folder looks like a Claude Desktop folder, not Claude Code (~/.claude).",
  "importCheck.codeNoCredentials":
    "Claude Code folder recognized, but without credentials (.credentials.json missing).",
  "importCheck.codeUnknown": "This folder does not look like a Claude Code folder.",
  "importCheck.betterFound": "A more likely folder was found.",
  "importCheck.keychainCredentials": "Credentials in the macOS Keychain",
};

type EnKey = keyof typeof en;
type StripPlural<K> = K extends `${infer B}_${"one" | "other"}` ? B : K;

/** Keys accepted by `t()`: plural variants are addressed by their base key. */
export type MessageKey = StripPlural<EnKey>;

/** Shape every translation must satisfy (extra plural categories allowed). */
export type Messages = Record<EnKey, string> & { [key: string]: string };

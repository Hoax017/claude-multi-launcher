// Generated from the official Claude Code environment variable reference
// (https://code.claude.com/docs/en/env-vars). Descriptions are short paraphrases.
// Excluded: variables managed by the launcher (CLAUDE_CONFIG_DIR), internal
// session markers, and variables the docs list as removed or no-op.

export type EnvVarType = "boolean" | "number" | "enum" | "string" | "secret";

export type EnvVarCategory =
  | "auth"
  | "models"
  | "disable"
  | "network"
  | "cache"
  | "mcp"
  | "telemetry"
  | "other";

export interface EnvVarSpec {
  name: string;
  type: EnvVarType;
  category: EnvVarCategory;
  description: string;
  values?: string[];
  default?: string;
}

export const ENV_CATEGORY_LABELS: Record<EnvVarCategory, string> = {
  auth: "Authentification et fournisseurs",
  models: "Modèles et raisonnement",
  disable: "Désactiver des fonctions",
  network: "Réseau, proxy et délais",
  cache: "Cache de prompts",
  mcp: "Serveurs MCP",
  telemetry: "Télémétrie et traces",
  other: "Autres réglages",
};

export const ENV_CATALOG: EnvVarSpec[] = [
  {
    "name": "ANTHROPIC_API_KEY",
    "type": "secret",
    "category": "auth",
    "description": "API key sent as X-Api-Key; overrides subscription login unless unset"
  },
  {
    "name": "ANTHROPIC_AUTH_TOKEN",
    "type": "secret",
    "category": "auth",
    "description": "Custom Authorization header value, sent with a Bearer prefix"
  },
  {
    "name": "ANTHROPIC_AWS_API_KEY",
    "type": "secret",
    "category": "auth",
    "description": "Workspace API key for Claude Platform on AWS, sent as x-api-key"
  },
  {
    "name": "ANTHROPIC_AWS_BASE_URL",
    "type": "string",
    "category": "auth",
    "description": "Override Claude Platform on AWS endpoint URL",
    "default": "https://aws-external-anthropic.{region}.api.aws"
  },
  {
    "name": "ANTHROPIC_AWS_WORKSPACE_ID",
    "type": "string",
    "category": "auth",
    "description": "Required workspace ID for Claude Platform on AWS, sent as anthropic-workspace-id header"
  },
  {
    "name": "ANTHROPIC_BASE_URL",
    "type": "string",
    "category": "auth",
    "description": "Override API endpoint to route requests through a proxy or gateway"
  },
  {
    "name": "ANTHROPIC_BEDROCK_BASE_URL",
    "type": "string",
    "category": "auth",
    "description": "Override Amazon Bedrock endpoint URL"
  },
  {
    "name": "ANTHROPIC_BEDROCK_MANTLE_BASE_URL",
    "type": "string",
    "category": "auth",
    "description": "Override Amazon Bedrock Mantle endpoint URL"
  },
  {
    "name": "ANTHROPIC_BEDROCK_REGION_PREFIX",
    "type": "enum",
    "category": "auth",
    "description": "Cross-region inference profile prefix tried first instead of the region-derived one",
    "values": [
      "us",
      "eu",
      "apac",
      "jp",
      "au",
      "global"
    ]
  },
  {
    "name": "ANTHROPIC_BEDROCK_SERVICE_TIER",
    "type": "enum",
    "category": "auth",
    "description": "Amazon Bedrock service tier",
    "values": [
      "default",
      "flex",
      "priority"
    ]
  },
  {
    "name": "ANTHROPIC_BETAS",
    "type": "string",
    "category": "auth",
    "description": "Comma-separated extra anthropic-beta header values to send with API requests"
  },
  {
    "name": "ANTHROPIC_CUSTOM_HEADERS",
    "type": "string",
    "category": "auth",
    "description": "Extra request headers, Name: Value format, newline-separated"
  },
  {
    "name": "ANTHROPIC_CUSTOM_MODEL_OPTION",
    "type": "string",
    "category": "models",
    "description": "Model ID added as a custom entry in the /model picker"
  },
  {
    "name": "ANTHROPIC_CUSTOM_MODEL_OPTION_DESCRIPTION",
    "type": "string",
    "category": "models",
    "description": "Display description for the custom /model picker entry",
    "default": "Custom model (<model-id>)"
  },
  {
    "name": "ANTHROPIC_CUSTOM_MODEL_OPTION_NAME",
    "type": "string",
    "category": "models",
    "description": "Display name for the custom /model picker entry"
  },
  {
    "name": "ANTHROPIC_CUSTOM_MODEL_OPTION_SUPPORTED_CAPABILITIES",
    "type": "string",
    "category": "models",
    "description": "Comma-separated capabilities of the custom model, e.g. effort,thinking"
  },
  {
    "name": "ANTHROPIC_DEFAULT_FABLE_MODEL",
    "type": "string",
    "category": "models",
    "description": "Model ID the fable alias resolves to; used for automatic fallback on third-party providers"
  },
  {
    "name": "ANTHROPIC_DEFAULT_FABLE_MODEL_DESCRIPTION",
    "type": "string",
    "category": "models",
    "description": "Display description for the pinned Fable model in /model picker"
  },
  {
    "name": "ANTHROPIC_DEFAULT_FABLE_MODEL_NAME",
    "type": "string",
    "category": "models",
    "description": "Display name for the pinned Fable model in /model picker"
  },
  {
    "name": "ANTHROPIC_DEFAULT_FABLE_MODEL_SUPPORTED_CAPABILITIES",
    "type": "string",
    "category": "models",
    "description": "Comma-separated capabilities of the pinned Fable model"
  },
  {
    "name": "ANTHROPIC_DEFAULT_HAIKU_MODEL",
    "type": "string",
    "category": "models",
    "description": "Model ID the haiku alias resolves to; also used for background work"
  },
  {
    "name": "ANTHROPIC_DEFAULT_HAIKU_MODEL_DESCRIPTION",
    "type": "string",
    "category": "models",
    "description": "Display description for the pinned Haiku model in /model picker"
  },
  {
    "name": "ANTHROPIC_DEFAULT_HAIKU_MODEL_NAME",
    "type": "string",
    "category": "models",
    "description": "Display name for the pinned Haiku model in /model picker"
  },
  {
    "name": "ANTHROPIC_DEFAULT_HAIKU_MODEL_SUPPORTED_CAPABILITIES",
    "type": "string",
    "category": "models",
    "description": "Comma-separated capabilities of the pinned Haiku model"
  },
  {
    "name": "ANTHROPIC_DEFAULT_MODEL",
    "type": "string",
    "category": "models",
    "description": "Model that new sessions start on by default (requires v2.1.236+)"
  },
  {
    "name": "ANTHROPIC_DEFAULT_OPUS_MODEL",
    "type": "string",
    "category": "models",
    "description": "Model ID the opus alias resolves to; used by opusplan in Plan Mode"
  },
  {
    "name": "ANTHROPIC_DEFAULT_OPUS_MODEL_DESCRIPTION",
    "type": "string",
    "category": "models",
    "description": "Display description for the pinned Opus model in /model picker"
  },
  {
    "name": "ANTHROPIC_DEFAULT_OPUS_MODEL_NAME",
    "type": "string",
    "category": "models",
    "description": "Display name for the pinned Opus model in /model picker"
  },
  {
    "name": "ANTHROPIC_DEFAULT_OPUS_MODEL_SUPPORTED_CAPABILITIES",
    "type": "string",
    "category": "models",
    "description": "Comma-separated capabilities of the pinned Opus model"
  },
  {
    "name": "ANTHROPIC_DEFAULT_SONNET_MODEL",
    "type": "string",
    "category": "models",
    "description": "Model ID the sonnet alias resolves to; used by opusplan outside Plan Mode"
  },
  {
    "name": "ANTHROPIC_DEFAULT_SONNET_MODEL_DESCRIPTION",
    "type": "string",
    "category": "models",
    "description": "Display description for the pinned Sonnet model in /model picker"
  },
  {
    "name": "ANTHROPIC_DEFAULT_SONNET_MODEL_NAME",
    "type": "string",
    "category": "models",
    "description": "Display name for the pinned Sonnet model in /model picker"
  },
  {
    "name": "ANTHROPIC_DEFAULT_SONNET_MODEL_SUPPORTED_CAPABILITIES",
    "type": "string",
    "category": "models",
    "description": "Comma-separated capabilities of the pinned Sonnet model"
  },
  {
    "name": "ANTHROPIC_FEDERATION_RULE_ID",
    "type": "string",
    "category": "auth",
    "description": "Federation rule ID for Workload Identity Federation; set with ANTHROPIC_ORGANIZATION_ID"
  },
  {
    "name": "ANTHROPIC_FOUNDRY_API_KEY",
    "type": "secret",
    "category": "auth",
    "description": "API key for Microsoft Foundry authentication"
  },
  {
    "name": "ANTHROPIC_FOUNDRY_AUTH_TOKEN",
    "type": "secret",
    "category": "auth",
    "description": "Bearer token for Microsoft Foundry (e.g. Entra token); takes precedence over API key (v2.1.203+)"
  },
  {
    "name": "ANTHROPIC_FOUNDRY_BASE_URL",
    "type": "string",
    "category": "auth",
    "description": "Full base URL for the Microsoft Foundry resource; alternative to ANTHROPIC_FOUNDRY_RESOURCE"
  },
  {
    "name": "ANTHROPIC_FOUNDRY_RESOURCE",
    "type": "string",
    "category": "auth",
    "description": "Microsoft Foundry resource name; required if ANTHROPIC_FOUNDRY_BASE_URL is unset"
  },
  {
    "name": "ANTHROPIC_GOOGLE_CLOUD_BASE_URL",
    "type": "string",
    "category": "auth",
    "description": "Override Claude Models on Google Cloud (Anthropic managed) endpoint URL"
  },
  {
    "name": "ANTHROPIC_GOOGLE_CLOUD_LOCATION",
    "type": "string",
    "category": "auth",
    "description": "Google Cloud location used in the Claude Models on Google Cloud request URL",
    "default": "global"
  },
  {
    "name": "ANTHROPIC_GOOGLE_CLOUD_PROJECT",
    "type": "string",
    "category": "auth",
    "description": "Google Cloud project ID for Claude Models on Google Cloud"
  },
  {
    "name": "ANTHROPIC_GOOGLE_CLOUD_WORKSPACE_ID",
    "type": "string",
    "category": "auth",
    "description": "Workspace ID for Claude Models on Google Cloud; required unless v2.1.307+ with base URL set"
  },
  {
    "name": "ANTHROPIC_MODEL",
    "type": "string",
    "category": "models",
    "description": "Name of the model setting to use; overridden by --model and /model"
  },
  {
    "name": "ANTHROPIC_ORGANIZATION_ID",
    "type": "string",
    "category": "auth",
    "description": "Organization ID for Workload Identity Federation; set with ANTHROPIC_FEDERATION_RULE_ID"
  },
  {
    "name": "ANTHROPIC_PROFILE",
    "type": "string",
    "category": "auth",
    "description": "Name of the Anthropic profile to authenticate with"
  },
  {
    "name": "ANTHROPIC_SMALL_FAST_MODEL",
    "type": "string",
    "category": "models",
    "description": "DEPRECATED: Haiku-class model name for background tasks"
  },
  {
    "name": "ANTHROPIC_SMALL_FAST_MODEL_AWS_REGION",
    "type": "string",
    "category": "models",
    "description": "Override AWS region for the Haiku-class model on Bedrock or Mantle"
  },
  {
    "name": "ANTHROPIC_VERTEX_BASE_URL",
    "type": "string",
    "category": "auth",
    "description": "Override Google Cloud Agent Platform endpoint URL"
  },
  {
    "name": "ANTHROPIC_VERTEX_PROJECT_ID",
    "type": "string",
    "category": "auth",
    "description": "GCP project ID for Google Cloud Agent Platform requests"
  },
  {
    "name": "ANTHROPIC_WORKSPACE_ID",
    "type": "string",
    "category": "auth",
    "description": "Workspace ID for workload identity federation when the rule spans several workspaces"
  },
  {
    "name": "API_FORCE_IDLE_TIMEOUT",
    "type": "boolean",
    "category": "network",
    "description": "Set 0 to disable, 1 to keep on for all providers, the 5-minute streaming body idle timeout",
    "default": "on for non-Anthropic providers"
  },
  {
    "name": "API_TIMEOUT_MS",
    "type": "number",
    "category": "network",
    "description": "Time in ms each API request attempt has to receive response headers",
    "default": "600000"
  },
  {
    "name": "AWS_BEARER_TOKEN_BEDROCK",
    "type": "secret",
    "category": "auth",
    "description": "Amazon Bedrock API key for authentication"
  },
  {
    "name": "BASH_DEFAULT_TIMEOUT_MS",
    "type": "number",
    "category": "network",
    "description": "Default timeout in ms for a foreground Bash or PowerShell tool command",
    "default": "120000"
  },
  {
    "name": "BASH_MAX_OUTPUT_LENGTH",
    "type": "number",
    "category": "other",
    "description": "Max characters of Bash output read back into a command result; ignored if bashOutputMaxChars is set",
    "default": "30000 (max 150000)"
  },
  {
    "name": "BASH_MAX_TIMEOUT_MS",
    "type": "number",
    "category": "network",
    "description": "Maximum timeout the model can set for a foreground Bash or PowerShell command, in ms",
    "default": "600000"
  },
  {
    "name": "BETA_TRACING_ENDPOINT",
    "type": "string",
    "category": "telemetry",
    "description": "OTLP/HTTP endpoint for detailed beta tracing; ignored in project and local settings"
  },
  {
    "name": "CCR_FORCE_BUNDLE",
    "type": "boolean",
    "category": "other",
    "description": "Force claude --cloud to bundle and upload local repo instead of cloning"
  },
  {
    "name": "CLAUDE_AGENT_SDK_DISABLE_BUILTIN_AGENTS",
    "type": "boolean",
    "category": "disable",
    "description": "Disable all built-in subagent types such as Explore and Plan (-p mode only)"
  },
  {
    "name": "CLAUDE_AGENT_SDK_MCP_NO_PREFIX",
    "type": "boolean",
    "category": "mcp",
    "description": "Skip the mcp__server__ prefix on tool names from SDK-created MCP servers"
  },
  {
    "name": "CLAUDE_ASYNC_AGENT_STALL_TIMEOUT_MS",
    "type": "number",
    "category": "network",
    "description": "Stall timeout in ms for subagents and workflow agents",
    "default": "600000"
  },
  {
    "name": "CLAUDE_AUTOCOMPACT_PCT_OVERRIDE",
    "type": "number",
    "category": "other",
    "description": "Percentage (1-100) of auto-compact window at which compaction triggers; cannot raise threshold"
  },
  {
    "name": "CLAUDE_AUTO_BACKGROUND_TASKS",
    "type": "boolean",
    "category": "other",
    "description": "Force-enable automatic backgrounding of long-running agent tasks"
  },
  {
    "name": "CLAUDE_AX_PREPARK_MS",
    "type": "number",
    "category": "other",
    "description": "Screen reader mode: ms to wait before writing a new or changed line; capped at 5000",
    "default": "0"
  },
  {
    "name": "CLAUDE_AX_SCREEN_READER",
    "type": "boolean",
    "category": "other",
    "description": "Render screen-reader friendly flat output; 0 forces it off"
  },
  {
    "name": "CLAUDE_AX_STARTUP_QUIET_MS",
    "type": "number",
    "category": "other",
    "description": "Screen reader mode: ms to hold first render after startup line; capped at 600000",
    "default": "3000"
  },
  {
    "name": "CLAUDE_BASH_MAINTAIN_PROJECT_WORKING_DIR",
    "type": "boolean",
    "category": "other",
    "description": "Return to original working directory after each Bash or PowerShell command in main session"
  },
  {
    "name": "CLAUDE_BYTE_STREAM_IDLE_TIMEOUT_MS",
    "type": "number",
    "category": "network",
    "description": "Timeout in ms for the byte-level streaming idle watchdog; clamped 10s to 30min"
  },
  {
    "name": "CLAUDE_CODE_ACCESSIBILITY",
    "type": "boolean",
    "category": "other",
    "description": "Keep native terminal cursor visible and disable inverted-text cursor indicator"
  },
  {
    "name": "CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD",
    "type": "boolean",
    "category": "other",
    "description": "Load memory files from --add-dir directories (CLAUDE.md, .claude/rules, CLAUDE.local.md)",
    "default": "off"
  },
  {
    "name": "CLAUDE_CODE_ALT_SCREEN_FULL_REPAINT",
    "type": "boolean",
    "category": "other",
    "description": "Repaint entire screen every frame in fullscreen rendering"
  },
  {
    "name": "CLAUDE_CODE_ALWAYS_ENABLE_EFFORT",
    "type": "boolean",
    "category": "models",
    "description": "Send effort parameter on every request even for unrecognized model IDs"
  },
  {
    "name": "CLAUDE_CODE_API_KEY_HELPER_TTL_MS",
    "type": "number",
    "category": "other",
    "description": "Interval in ms at which apiKeyHelper credentials are refreshed"
  },
  {
    "name": "CLAUDE_CODE_ARTIFACT_AUTO_OPEN",
    "type": "boolean",
    "category": "other",
    "description": "Set 0 to stop opening the browser when a new artifact is published"
  },
  {
    "name": "CLAUDE_CODE_ARTIFACT_COMMENTS",
    "type": "boolean",
    "category": "other",
    "description": "Set 0 to stop the Artifact tool reading and replying to artifact comments"
  },
  {
    "name": "CLAUDE_CODE_ARTIFACT_COMMENTS_AUTOREACT",
    "type": "boolean",
    "category": "other",
    "description": "Set 0 to stop Claude replying on its own to artifact comments"
  },
  {
    "name": "CLAUDE_CODE_ARTIFACT_PUBLISH_EDITS",
    "type": "boolean",
    "category": "other",
    "description": "Set 0 to stop applying small changes to an artifact's local file when publishing"
  },
  {
    "name": "CLAUDE_CODE_ATTRIBUTION_HEADER",
    "type": "boolean",
    "category": "other",
    "description": "Set 0 to omit the attribution block (client version and prompt fingerprint) from system prompt"
  },
  {
    "name": "CLAUDE_CODE_AUTO_COMPACT_WINDOW",
    "type": "number",
    "category": "other",
    "description": "Auto-compact window size in tokens (100000 or more); suffixed values like 200k need v2.1.304+"
  },
  {
    "name": "CLAUDE_CODE_AUTO_CONNECT_IDE",
    "type": "boolean",
    "category": "other",
    "description": "Override automatic IDE connection; false prevents it, true forces an attempt"
  },
  {
    "name": "CLAUDE_CODE_AUTO_MODE_MODEL",
    "type": "string",
    "category": "models",
    "description": "Model for auto mode classifier requests; use a full model ID (v2.1.302+)"
  },
  {
    "name": "CLAUDE_CODE_AUTO_MODE_SERVER",
    "type": "boolean",
    "category": "other",
    "description": "Set 0 to use Claude Code's own classifier instead of server-side auto mode review"
  },
  {
    "name": "CLAUDE_CODE_AUTOMOUNT_ROOTS",
    "type": "string",
    "category": "other",
    "description": "Automount root folders to skip when looking up CLAUDE.md, skills, .mcp.json (: or ; separated)"
  },
  {
    "name": "CLAUDE_CODE_AWS_CHAIN_RESOLVE_TIMEOUT_MS",
    "type": "number",
    "category": "network",
    "description": "Time to wait for the AWS default credential chain before the request fails",
    "default": "60000"
  },
  {
    "name": "CLAUDE_CODE_BASH_EDIT_DIFF",
    "type": "boolean",
    "category": "other",
    "description": "Set 0 to turn off, or 1 to record, the diff of files changed during a Bash command"
  },
  {
    "name": "CLAUDE_CODE_BG_TASKS_REPORT_RUNNING",
    "type": "boolean",
    "category": "other",
    "description": "Set 0 so non-interactive sessions report idle at turn end even while background work runs",
    "default": "running status held while background work runs (v2.1.269+)"
  },
  {
    "name": "CLAUDE_CODE_BS_AS_CTRL_BACKSPACE",
    "type": "boolean",
    "category": "other",
    "description": "0 reads 0x08 as plain Backspace; 1 reads it as Ctrl+Backspace",
    "default": "platform-dependent"
  },
  {
    "name": "CLAUDE_CODE_CERT_STORE",
    "type": "enum",
    "category": "network",
    "description": "Comma-separated CA certificate sources for TLS",
    "values": [
      "bundled",
      "system"
    ],
    "default": "bundled,system"
  },
  {
    "name": "CLAUDE_CODE_CLIENT_CERT",
    "type": "string",
    "category": "network",
    "description": "Path to client certificate file for mTLS authentication"
  },
  {
    "name": "CLAUDE_CODE_CLIENT_KEY",
    "type": "string",
    "category": "network",
    "description": "Path to client private key file for mTLS authentication"
  },
  {
    "name": "CLAUDE_CODE_CLIENT_KEY_PASSPHRASE",
    "type": "secret",
    "category": "auth",
    "description": "Passphrase for the encrypted CLAUDE_CODE_CLIENT_KEY (optional)"
  },
  {
    "name": "CLAUDE_CODE_CONFIG_LOCK_WAIT_MS",
    "type": "number",
    "category": "other",
    "description": "ms that MCP add/remove waits for the ~/.claude.json lock before failing (v2.1.318+)",
    "default": "about 10000-20000 when unset"
  },
  {
    "name": "CLAUDE_CODE_DEBUG_LOGS_DIR",
    "type": "string",
    "category": "other",
    "description": "Override debug log file path (a file path, not a directory); does not enable logging alone",
    "default": "~/.claude/debug/<session-id>.txt"
  },
  {
    "name": "CLAUDE_CODE_DEBUG_LOG_LEVEL",
    "type": "enum",
    "category": "other",
    "description": "Minimum level written to the debug log file",
    "values": [
      "verbose",
      "debug",
      "info",
      "warn",
      "error"
    ],
    "default": "debug"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_1M_CONTEXT",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to turn off 1M context window support"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_ADAPTIVE_THINKING",
    "type": "boolean",
    "category": "models",
    "description": "Set 1 to fall back to fixed thinking budget on Opus 4.6 and Sonnet 4.6"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_ADVISOR_TOOL",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to disable the advisor tool and the /advisor command"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_AGENT_VIEW",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to turn off background agents and agent view (same as disableAgentView)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_ALTERNATE_SCREEN",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to disable fullscreen rendering and use the classic main-screen renderer"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_ARTIFACT",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to turn off the Artifact tool"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_ATTACHMENTS",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to send @ file mentions as plain text instead of expanding them"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_AUTH_REFRESH_LOCK",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 so gcpAuthRefresh or awsAuthRefresh runs in the process itself (v2.1.286+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_AUTO_MEMORY",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to disable auto memory; 0 forces it on"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_BACKGROUND_TASKS",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to remove background run options and automatic backgrounding"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_BEDROCK_CONTENT_TYPE_DEFAULT",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to stop treating header-less Bedrock streams as binary event streams (v2.1.239+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_BEDROCK_CONTENT_TYPE_GUARD",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to skip the Bedrock event-stream content-type check (v2.1.208+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_BG_EXIT_HANDOFF",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to stop background work being handed to the next process on supervisor restart (v2.1.196+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_BG_SHELL_PRESSURE_REAP",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to stop terminating background shells under memory pressure (v2.1.193+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_BG_STABLE_PATH",
    "type": "boolean",
    "category": "disable",
    "description": "macOS native installer: set 1 to run background host from the installed binary (v2.1.295+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_BUNDLED_SKILLS",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to disable bundled skills and workflows (same as disableBundledSkills)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_CFC_PROMPT",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to omit the Chrome section of the system prompt (v2.1.257+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_CLAUDE_MDS",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to prevent loading any CLAUDE.md memory files"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_CRON",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to disable session-scoped scheduled tasks and the /loop skill"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_DANGEROUS_RM_TIMEOUT",
    "type": "boolean",
    "category": "network",
    "description": "Set 1 to turn off the auto and bypassPermissions time limit on critical-path removals (v2.1.281+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_DEFERRED_TOOL_RESUME",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to skip a deferred tool call when resuming with -p (v2.1.328+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to strip pre-release beta headers and fields from API requests"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_EXPLORE_PLAN_AGENTS",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to disable built-in Explore and Plan subagents (v2.1.198+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_FAST_MODE",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to disable fast mode"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_FEATURE_FLAGS",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to turn off feature-flag fetching (v2.1.319+); older name DISABLE_GROWTHBOOK"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_FEEDBACK_SURVEY",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to disable the How is Claude doing session quality surveys"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_FILE_CHECKPOINTING",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to disable file checkpointing and /rewind code restore"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_FILE_MENTIONS",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to stop expanding @ mentions of files and directories (v2.1.299+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_GIT_INSTRUCTIONS",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to remove built-in commit and PR workflow instructions and git status snapshot"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_INLINE_SHELL_RM_PROMPT",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to stop reading shell -c scripts for critical-path removal checks (v2.1.288+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_LEGACY_MODEL_REMAP",
    "type": "boolean",
    "category": "models",
    "description": "Set 1 to prevent remapping Opus 4 and 4.1 to current Opus on the Anthropic API"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_MCP_TASK_BACKGROUND",
    "type": "boolean",
    "category": "mcp",
    "description": "Set 1 so Claude waits for MCP task results in interactive sessions (v2.1.304+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_MODEL_ACCESS_FALLBACK",
    "type": "boolean",
    "category": "models",
    "description": "Set 1 to stop switching to an older model on mid-session access loss (v2.1.285+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_MOUNTED_DRIVE_RM_PROMPT",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to turn off the mounted drive prompt for paths like /Volumes/USB (v2.1.304+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_MOUSE",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to disable mouse tracking in fullscreen rendering"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_MOUSE_CLICKS",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to disable click, drag, and hover in fullscreen while keeping wheel scroll (v2.1.195+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_MTLS_RELOAD_ON_STALE_CONNECTION",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to stop re-reading mTLS cert and key on connection errors (v2.1.232+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC",
    "type": "boolean",
    "category": "disable",
    "description": "Any non-empty value disables nonessential traffic; 0 or false also disable it"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_NONSTREAMING_FALLBACK",
    "type": "boolean",
    "category": "network",
    "description": "Set 1 to disable non-streaming fallback after a mid-stream failure"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_NOTIFICATION_PRESENCE_CHECK",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to keep PushNotification desktop alerts while terminal is focused (v2.1.193+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_OFFICIAL_MARKETPLACE_AUTOINSTALL",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to disable automatic registration of the official plugin marketplace"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_PERMISSION_PROMPT_NOTIFY_HOOKS",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to stop Notification hooks for unanswered permission requests in SDK hosts (v2.1.233+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_POLICY_SKILLS",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to skip skills from the system-wide managed skills directory"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_POWERSHELL_CMD_RM_DENY",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to turn off the PowerShell check denying cmd rd, rmdir, del, erase on system paths (v2.1.283+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_PROXY_SCHEME_REPAIR",
    "type": "boolean",
    "category": "network",
    "description": "Set 1 to stop at startup on a plain host:port HTTPS_PROXY value (v2.1.327+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_REFUSAL_FALLBACK",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to turn off automatic model switch when a safety classifier flags a request"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_RESPONSE_COMPRESSION",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to request uncompressed model responses behind a proxy (v2.1.331+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_SHELL_HEAD_START",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to stop shell startup files running early while the first Bash command is written (v2.1.327+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_SHIP",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to turn off /ship and /steward (v2.1.331+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_STRUCTURED_OUTPUTS",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to stop sending structured-output fields to gateways that reject them (v2.1.288+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_SUBSTITUTION_RM_PROMPT",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to turn off the critical-path check for rm on command substitution output (v2.1.281+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_TERMINAL_TITLE",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to disable automatic terminal title updates and terminal status reports"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_THINKING",
    "type": "boolean",
    "category": "models",
    "description": "Set 1 to omit the thinking parameter from API requests (compatibility for gateways)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_ULTRAREVIEW_TRUST_CHECK",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 so claude ultrareview skips the workspace trust error when no terminal or CI=true (v2.1.309+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_ULTRATHINK",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to turn off the ultrathink keyword (v2.1.316+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_UNKNOWN_MODEL_WINDOW_ENFORCEMENT",
    "type": "boolean",
    "category": "models",
    "description": "Set 1 to skip proactive auto-compaction for unrecognized model IDs (v2.1.223+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_VIRTUAL_SCROLL",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to disable virtual scrolling in fullscreen and render every message"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_WEB_FETCH",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to turn off the WebFetch tool; WebSearch stays available (v2.1.285+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_WINDOWS_SHELL_LAUNCHER",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to start PowerShell commands directly instead of through cmd.exe launcher (v2.1.269+)"
  },
  {
    "name": "CLAUDE_CODE_DISABLE_WORKFLOWS",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to disable workflows (same as disableWorkflows)"
  },
  {
    "name": "CLAUDE_CODE_DROP_UNAVAILABLE_DEFERRED_TOOL",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to drop a deferred tool call whose tool is unavailable on resume with -p (v2.1.319+)"
  },
  {
    "name": "CLAUDE_CODE_EFFORT_LEVEL",
    "type": "enum",
    "category": "models",
    "description": "Effort level for supported models; overrides --effort, /effort and effort settings; auto or unset sends none",
    "values": [
      "low",
      "medium",
      "high",
      "xhigh",
      "max",
      "auto",
      "unset"
    ]
  },
  {
    "name": "CLAUDE_CODE_EMIT_SESSION_STATE_EVENTS",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to add session_state_changed messages to the message stream"
  },
  {
    "name": "CLAUDE_CODE_ENABLE_AWAY_SUMMARY",
    "type": "boolean",
    "category": "other",
    "description": "Override session recap: 0 forces off, 1 forces on when awaySummaryEnabled is false"
  },
  {
    "name": "CLAUDE_CODE_ENABLE_BACKGROUND_PLUGIN_REFRESH",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to refresh plugin state at turn boundaries in non-interactive mode after background install",
    "default": "off"
  },
  {
    "name": "CLAUDE_CODE_ENABLE_CFC",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to start a CLI session with Chrome integration on, 0 to start with it off"
  },
  {
    "name": "CLAUDE_CODE_ENABLE_FEEDBACK_SURVEY_FOR_OTEL",
    "type": "boolean",
    "category": "telemetry",
    "description": "Set 1 to send the feedback survey only to your OpenTelemetry collector when nonessential traffic is blocked"
  },
  {
    "name": "CLAUDE_CODE_ENABLE_FINE_GRAINED_TOOL_STREAMING",
    "type": "boolean",
    "category": "network",
    "description": "Stream tool call inputs as generated; 0 opts out, 1 forces on behind a proxy",
    "default": "on for Anthropic API"
  },
  {
    "name": "CLAUDE_CODE_ENABLE_GATEWAY_MODEL_DISCOVERY",
    "type": "boolean",
    "category": "models",
    "description": "Set 1 to fill /model picker from the gateway /v1/models endpoint",
    "default": "off"
  },
  {
    "name": "CLAUDE_CODE_ENABLE_PROMPT_SUGGESTION",
    "type": "boolean",
    "category": "other",
    "description": "Set false to turn off prompt suggestions; overrides promptSuggestionEnabled (v2.1.238+)"
  },
  {
    "name": "CLAUDE_CODE_ENABLE_SHARE_BUNDLE",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 so /share saves report and transcript to a local archive (v2.1.299+)"
  },
  {
    "name": "CLAUDE_CODE_ENABLE_TASKS",
    "type": "boolean",
    "category": "other",
    "description": "Set 0 to use the legacy TodoWrite tool instead of the Task tools",
    "default": "Task tools (TaskCreate, TaskUpdate, TaskGet, TaskList)"
  },
  {
    "name": "CLAUDE_CODE_ENABLE_TELEMETRY",
    "type": "boolean",
    "category": "telemetry",
    "description": "Set 1 to enable OpenTelemetry metrics and logging; required before OTel exporters"
  },
  {
    "name": "CLAUDE_CODE_ENABLE_TODO_TOOLS",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to get task-tracking tools on every model (v2.1.233+)"
  },
  {
    "name": "CLAUDE_CODE_EVEN_MORE_DANGEROUSLY_SKIP_PERMISSIONS",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to run dangerous rm commands with no prompt in bypassPermissions mode (v2.1.311+)"
  },
  {
    "name": "CLAUDE_CODE_EXIT_AFTER_STOP_DELAY",
    "type": "number",
    "category": "other",
    "description": "ms to wait after the query loop goes idle before exiting (SDK and scripts)"
  },
  {
    "name": "CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to enable experimental agent teams",
    "default": "off"
  },
  {
    "name": "CLAUDE_CODE_EXPERIMENTAL_CODE_MODE",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to start sessions in Code Mode; 0 keeps it off"
  },
  {
    "name": "CLAUDE_CODE_EXTRA_BODY",
    "type": "string",
    "category": "other",
    "description": "JSON object merged into top level of model request bodies"
  },
  {
    "name": "CLAUDE_CODE_FILE_READ_MAX_OUTPUT_TOKENS",
    "type": "number",
    "category": "other",
    "description": "Override token limit for file reads",
    "default": "25000"
  },
  {
    "name": "CLAUDE_CODE_FORCE_SESSION_PERSISTENCE",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to force transcript persistence even when launched inside another Claude Code session"
  },
  {
    "name": "CLAUDE_CODE_FORCE_STRIKETHROUGH",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to force ~~text~~ strikethrough rendering when terminal is not auto-detected"
  },
  {
    "name": "CLAUDE_CODE_FORCE_SYNC_OUTPUT",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to force-enable DEC mode 2026 synchronized output"
  },
  {
    "name": "CLAUDE_CODE_FORCE_TERMINAL_IMAGES",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to draw mod Image elements as pictures via kitty graphics protocol"
  },
  {
    "name": "CLAUDE_CODE_FORK_SUBAGENT",
    "type": "boolean",
    "category": "other",
    "description": "Fork mode lets Claude start forks itself; set 0 to turn it off",
    "default": "on"
  },
  {
    "name": "CLAUDE_CODE_FORWARD_SUBAGENT_TEXT",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to emit subagent text and thinking in claude -p stream-json output (v2.1.211+)"
  },
  {
    "name": "CLAUDE_CODE_FULL_SIGN_IN_LINK",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to print the full login URL (v2.1.330+)"
  },
  {
    "name": "CLAUDE_CODE_GATEWAY_HINT_HEADERS",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to send gateway hint headers on proxies and third-party providers; 0 stops them (v2.1.273+)"
  },
  {
    "name": "CLAUDE_CODE_GATEWAY_MODEL_DISCOVERY_TIMEOUT_MS",
    "type": "number",
    "category": "models",
    "description": "Timeout in ms for gateway model discovery request (plain digits; v2.1.269+)",
    "default": "3000"
  },
  {
    "name": "CLAUDE_CODE_GIT_BASH_PATH",
    "type": "string",
    "category": "other",
    "description": "Windows only: path to Git Bash bash.exe when not on PATH"
  },
  {
    "name": "CLAUDE_CODE_GLOB_HIDDEN",
    "type": "boolean",
    "category": "other",
    "description": "Set false to exclude dotfiles from Glob tool results",
    "default": "true (dotfiles included)"
  },
  {
    "name": "CLAUDE_CODE_GLOB_NO_IGNORE",
    "type": "boolean",
    "category": "other",
    "description": "Set false to make the Glob tool respect .gitignore",
    "default": "true (gitignored files included)"
  },
  {
    "name": "CLAUDE_CODE_GLOB_TIMEOUT_SECONDS",
    "type": "number",
    "category": "network",
    "description": "Timeout in seconds for Glob and Grep searches",
    "default": "20 (60 on WSL)"
  },
  {
    "name": "CLAUDE_CODE_GOAL_CHECKIN_MINUTES",
    "type": "number",
    "category": "other",
    "description": "Minutes before Claude is asked to check on an active goal; 0 turns check-ins off (v2.1.234+)",
    "default": "30 (max 10080)"
  },
  {
    "name": "CLAUDE_CODE_GZIP_REQUEST_BODIES",
    "type": "boolean",
    "category": "other",
    "description": "Set 0 to turn off gzip of request bodies sent to api.anthropic.com",
    "default": "on"
  },
  {
    "name": "CLAUDE_CODE_HIDE_CWD",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to hide the working directory in the startup logo"
  },
  {
    "name": "CLAUDE_CODE_IDE_HOST_OVERRIDE",
    "type": "string",
    "category": "other",
    "description": "Override host address used to connect to the IDE extension"
  },
  {
    "name": "CLAUDE_CODE_IDE_SKIP_AUTO_INSTALL",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to stop /ide from installing the IDE extension"
  },
  {
    "name": "CLAUDE_CODE_IDE_SKIP_VALID_CHECK",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to skip IDE lockfile validation during connection"
  },
  {
    "name": "CLAUDE_CODE_IDLE_COMPACT_MIN_TOKENS",
    "type": "number",
    "category": "other",
    "description": "Context size in tokens at which idle compaction applies; values below 100000 raised to 100000 (v2.1.290+)",
    "default": "200000"
  },
  {
    "name": "CLAUDE_CODE_LOOP_KEEPALIVE",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to run one extra iteration of a self-paced /loop that has nothing scheduled"
  },
  {
    "name": "CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS",
    "type": "number",
    "category": "other",
    "description": "Max subagents running at once per session before Agent tool refuses (v2.1.217+)",
    "default": "20"
  },
  {
    "name": "CLAUDE_CODE_MAX_CONTEXT_TOKENS",
    "type": "number",
    "category": "other",
    "description": "Override context window size assumed for the active model"
  },
  {
    "name": "CLAUDE_CODE_MAX_MCP_DESCRIPTION_LENGTH",
    "type": "number",
    "category": "mcp",
    "description": "Max characters of MCP tool descriptions and server instructions sent to the model (v2.1.280+)",
    "default": "4096 (16384 for tool-search tools)"
  },
  {
    "name": "CLAUDE_CODE_MAX_OUTPUT_TOKENS",
    "type": "number",
    "category": "other",
    "description": "Max output tokens per request; capped at the model's limit",
    "default": "model-dependent; 32000 for unknown models, cap 128000"
  },
  {
    "name": "CLAUDE_CODE_MAX_RETRIES",
    "type": "number",
    "category": "network",
    "description": "Retry count for failed API requests; capped at 15 since v2.1.186 unless watchdog is set",
    "default": "10"
  },
  {
    "name": "CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH",
    "type": "number",
    "category": "other",
    "description": "Subagent layers allowed below main conversation; 1 disables nesting (v2.1.217+)",
    "default": "3"
  },
  {
    "name": "CLAUDE_CODE_MAX_TURNS",
    "type": "number",
    "category": "other",
    "description": "Caps agentic turns when no explicit limit is passed; same as --max-turns"
  },
  {
    "name": "CLAUDE_CODE_MAX_WEB_SEARCHES_PER_SESSION",
    "type": "number",
    "category": "other",
    "description": "Cap on WebSearch calls per session (v2.1.212+)",
    "default": "200"
  },
  {
    "name": "CLAUDE_CODE_MCP_ALLOWLIST_ENV",
    "type": "boolean",
    "category": "mcp",
    "description": "Set 1 to spawn stdio MCP servers with only a baseline env plus the server's configured env"
  },
  {
    "name": "CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS",
    "type": "number",
    "category": "mcp",
    "description": "ms before a running MCP tool call moves to background; 0 turns it off (v2.1.212+)",
    "default": "120000"
  },
  {
    "name": "CLAUDE_CODE_MCP_STARTUP_WAIT_MS",
    "type": "number",
    "category": "mcp",
    "description": "ms the first turn of a non-interactive session waits for connecting MCP servers (v2.1.274+)"
  },
  {
    "name": "CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT",
    "type": "number",
    "category": "mcp",
    "description": "Idle timeout in ms for MCP tool calls with no response; 0 disables (v2.1.187+)",
    "default": "300000 network, 1800000 stdio"
  },
  {
    "name": "CLAUDE_CODE_NATIVE_CURSOR",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to show the terminal's own cursor at the input caret"
  },
  {
    "name": "CLAUDE_CODE_NEW_INIT",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to make /init run an interactive setup flow"
  },
  {
    "name": "CLAUDE_CODE_NONBLOCKING_STDOUT",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to write terminal output through a non-blocking descriptor (v2.1.261+)"
  },
  {
    "name": "CLAUDE_CODE_NONSTREAMING_TIMEOUT_RETRIES",
    "type": "number",
    "category": "network",
    "description": "Limit re-sends of timed-out non-streaming requests; 0 fails on first timeout (v2.1.285+)"
  },
  {
    "name": "CLAUDE_CODE_NO_FLICKER",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to enable fullscreen rendering (research preview)"
  },
  {
    "name": "CLAUDE_CODE_OAUTH_REFRESH_TOKEN",
    "type": "secret",
    "category": "auth",
    "description": "OAuth refresh token exchanged by claude auth login; requires CLAUDE_CODE_OAUTH_SCOPES; ignored in project settings"
  },
  {
    "name": "CLAUDE_CODE_OAUTH_SCOPES",
    "type": "string",
    "category": "auth",
    "description": "Space-separated OAuth scopes the refresh token was issued with"
  },
  {
    "name": "CLAUDE_CODE_OAUTH_TOKEN",
    "type": "secret",
    "category": "auth",
    "description": "OAuth access token for SDK and automation; generate with claude setup-token"
  },
  {
    "name": "CLAUDE_CODE_OTEL_CONTENT_MAX_LENGTH",
    "type": "number",
    "category": "telemetry",
    "description": "Max length of content-bearing OTel attributes in UTF-16 units (v2.1.214+)",
    "default": "61440"
  },
  {
    "name": "CLAUDE_CODE_OTEL_DIAG_STDERR",
    "type": "boolean",
    "category": "telemetry",
    "description": "Set 1 to write OTel exporter diagnostic errors to stderr (v2.1.179+)"
  },
  {
    "name": "CLAUDE_CODE_OTEL_FLUSH_TIMEOUT_MS",
    "type": "number",
    "category": "telemetry",
    "description": "Timeout in ms for flushing pending OpenTelemetry spans",
    "default": "5000"
  },
  {
    "name": "CLAUDE_CODE_OTEL_HEADERS_HELPER_DEBOUNCE_MS",
    "type": "number",
    "category": "telemetry",
    "description": "Interval in ms for refreshing dynamic OpenTelemetry headers",
    "default": "1740000"
  },
  {
    "name": "CLAUDE_CODE_OTEL_SHUTDOWN_TIMEOUT_MS",
    "type": "number",
    "category": "telemetry",
    "description": "Timeout in ms for the OTel exporter to finish on shutdown",
    "default": "2000"
  },
  {
    "name": "CLAUDE_CODE_OVERLOADED_RETRY_BASE_DELAY_MS",
    "type": "number",
    "category": "network",
    "description": "Starting backoff delay in ms for retries after a 529 overloaded error (v2.1.292+)",
    "default": "500 (range 500-32000)"
  },
  {
    "name": "CLAUDE_CODE_OVERLOADED_RETRY_MAX_DELAY_MS",
    "type": "number",
    "category": "network",
    "description": "Backoff ceiling in ms for retries after a 529 overloaded error (v2.1.296+)",
    "default": "32000 (range 32000-300000)"
  },
  {
    "name": "CLAUDE_CODE_PACKAGE_MANAGER_AUTO_UPDATE",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to let the package manager upgrade run in background (Homebrew and WinGet only)"
  },
  {
    "name": "CLAUDE_CODE_PERFORCE_MODE",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to enable Perforce-aware write protection"
  },
  {
    "name": "CLAUDE_CODE_PLUGIN_CACHE_DIR",
    "type": "string",
    "category": "cache",
    "description": "Override the plugins root directory (parent of marketplaces and plugin cache)",
    "default": "~/.claude/plugins"
  },
  {
    "name": "CLAUDE_CODE_PLUGIN_DIRS",
    "type": "string",
    "category": "other",
    "description": "Plugin directories loaded for the session like --plugin-dir; : or ; separated (v2.1.280+)"
  },
  {
    "name": "CLAUDE_CODE_PLUGIN_DIR_WATCH",
    "type": "boolean",
    "category": "other",
    "description": "Controls whether mods reload on code change; 1 reloads all, 0 turns reloading off (v2.1.287+)"
  },
  {
    "name": "CLAUDE_CODE_PLUGIN_GIT_TIMEOUT_MS",
    "type": "number",
    "category": "network",
    "description": "Timeout in ms for cloning or refreshing a plugin marketplace",
    "default": "120000"
  },
  {
    "name": "CLAUDE_CODE_PLUGIN_KEEP_MARKETPLACE_ON_FAILURE",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to keep the existing marketplace checkout when refresh cannot reach the remote"
  },
  {
    "name": "CLAUDE_CODE_PLUGIN_PREFER_HTTPS",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to clone GitHub owner/repo shorthand sources over HTTPS instead of SSH"
  },
  {
    "name": "CLAUDE_CODE_PLUGIN_SEED_DIR",
    "type": "string",
    "category": "other",
    "description": "Read-only plugin seed directories, : or ; separated, pre-populated for containers"
  },
  {
    "name": "CLAUDE_CODE_POWERSHELL_RESPECT_EXECUTION_POLICY",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to stop passing -ExecutionPolicy Bypass to PowerShell and respect machine policy"
  },
  {
    "name": "CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS",
    "type": "number",
    "category": "other",
    "description": "Ceiling in ms on idle waiting for background work after the final turn with -p; 0 waits indefinitely (v2.1.182+)",
    "default": "600000"
  },
  {
    "name": "CLAUDE_CODE_PROCESS_WRAPPER",
    "type": "string",
    "category": "other",
    "description": "Argv-prefix corporate launcher for processes Claude Code starts; set in user or managed env block (v2.1.208+)"
  },
  {
    "name": "CLAUDE_CODE_PROJECT_DIR_NAME",
    "type": "string",
    "category": "other",
    "description": "Name of the projects/ directory under CLAUDE_CONFIG_DIR for transcripts; env-only (v2.1.234+)"
  },
  {
    "name": "CLAUDE_CODE_PROMPT_CACHE_TTL",
    "type": "enum",
    "category": "cache",
    "description": "Prompt cache TTL for the main conversation; takes precedence over promptCacheTtl (v2.1.242+)",
    "values": [
      "5m",
      "1h"
    ]
  },
  {
    "name": "CLAUDE_CODE_PROPAGATE_TRACEPARENT",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to propagate W3C trace context when ANTHROPIC_BASE_URL points at a custom proxy"
  },
  {
    "name": "CLAUDE_CODE_PROVIDER_MANAGED_BY_HOST",
    "type": "boolean",
    "category": "other",
    "description": "Set by host apps embedding Claude Code to take over provider routing and model selection"
  },
  {
    "name": "CLAUDE_CODE_PROXY_RESOLVES_HOSTS",
    "type": "boolean",
    "category": "network",
    "description": "Set 1 to let the proxy perform DNS resolution instead of the caller"
  },
  {
    "name": "CLAUDE_CODE_RESTRICTED",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to start in restricted mode, same as --restricted (v2.1.248+)"
  },
  {
    "name": "CLAUDE_CODE_RESUME_HINT_COMMAND",
    "type": "string",
    "category": "other",
    "description": "Wrapper command name printed at exit as the resume hint (v2.1.323+)"
  },
  {
    "name": "CLAUDE_CODE_RESUME_INTERRUPTED_TURN",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to auto-resume a turn when the previous session ended mid-turn; 0 or unset turns it off"
  },
  {
    "name": "CLAUDE_CODE_RESUME_INTERRUPTED_TURN_MAX_AGE_MS",
    "type": "number",
    "category": "other",
    "description": "Max age in ms of last transcript message for an interrupted turn to auto-resume (v2.1.211+)",
    "default": "unset or 0 = no bound (some turns 6 hours)"
  },
  {
    "name": "CLAUDE_CODE_RESUME_PROMPT",
    "type": "string",
    "category": "other",
    "description": "Override the continuation message sent when resuming an interrupted turn or deferred tool call",
    "default": "Continue from where you left off."
  },
  {
    "name": "CLAUDE_CODE_RESUME_SHOWS_CUT_OFF_CALLS",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to keep interrupted tool calls, marked cut off, in a resumed turn (v2.1.309+)"
  },
  {
    "name": "CLAUDE_CODE_RETRY_WATCHDOG",
    "type": "boolean",
    "category": "network",
    "description": "Set 1 to keep retrying 429 and 529 errors past CLAUDE_CODE_MAX_RETRIES for unattended sessions (v2.1.186+)"
  },
  {
    "name": "CLAUDE_CODE_RETRY_WATCHDOG_MAX_WAIT_MS",
    "type": "number",
    "category": "network",
    "description": "Max ms each request spends waiting out 429 and 529 errors under the watchdog (v2.1.295+)",
    "default": "no limit when unset"
  },
  {
    "name": "CLAUDE_CODE_RETRY_WATCHDOG_USAGE_LIMIT_RECHECK_MS",
    "type": "number",
    "category": "network",
    "description": "Min interval in ms between checks whether a usage limit has lifted, 60000 to 10800000 (v2.1.305+)"
  },
  {
    "name": "CLAUDE_CODE_SAFE_MODE",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to start with CLAUDE.md, plugins, hooks, MCP and other customizations disabled; same as --safe-mode"
  },
  {
    "name": "CLAUDE_CODE_SCRIPT_CAPS",
    "type": "string",
    "category": "other",
    "description": "JSON object limiting how many times matched scripts may run per session under subprocess scrub"
  },
  {
    "name": "CLAUDE_CODE_SCROLL_SPEED",
    "type": "number",
    "category": "other",
    "description": "Mouse wheel scroll multiplier in fullscreen rendering; positive, up to 20; ignored in JetBrains terminal"
  },
  {
    "name": "CLAUDE_CODE_SEND_FEEDBACK",
    "type": "boolean",
    "category": "other",
    "description": "Set 0 to turn off Claude-drafted feedback for a session; 1 turns it on where account has access"
  },
  {
    "name": "CLAUDE_CODE_SESSIONEND_HOOKS_TIMEOUT_MS",
    "type": "number",
    "category": "network",
    "description": "Time budget in ms for SessionEnd hooks; also default per-hook timeout, up to 60 s",
    "default": "1500"
  },
  {
    "name": "CLAUDE_CODE_SHELL",
    "type": "string",
    "category": "other",
    "description": "Shell used to run Bash tool commands; path to bash or zsh; other shells unsupported"
  },
  {
    "name": "CLAUDE_CODE_SHELL_PREFIX",
    "type": "string",
    "category": "other",
    "description": "Command prefix that wraps shell commands Claude Code spawns, e.g. for auditing"
  },
  {
    "name": "CLAUDE_CODE_SIMPLE",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 for minimal system prompt and Bash, file read and file edit tools only; same as --bare"
  },
  {
    "name": "CLAUDE_CODE_SIMPLE_SYSTEM_PROMPT",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 for the shorter system prompt on any model; 0, false, no or off forces the full prompt"
  },
  {
    "name": "CLAUDE_CODE_SKIP_ANTHROPIC_AWS_AUTH",
    "type": "boolean",
    "category": "auth",
    "description": "Skip client-side auth for Claude Platform on AWS, for gateways that sign requests"
  },
  {
    "name": "CLAUDE_CODE_SKIP_ANTHROPIC_GOOGLE_CLOUD_AUTH",
    "type": "boolean",
    "category": "auth",
    "description": "Skip Google Cloud auth for Claude Models on Google Cloud, for gateways attaching credentials"
  },
  {
    "name": "CLAUDE_CODE_SKIP_AWS_CRED_CACHE",
    "type": "boolean",
    "category": "cache",
    "description": "Set 1 to turn off the in-process cache of AWS default credential chain results (v2.1.207+)"
  },
  {
    "name": "CLAUDE_CODE_SKIP_BEDROCK_AUTH",
    "type": "boolean",
    "category": "auth",
    "description": "Skip AWS authentication for Amazon Bedrock, e.g. behind an LLM gateway"
  },
  {
    "name": "CLAUDE_CODE_SKIP_FAST_MODE_NETWORK_ERRORS",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to treat a failed fast mode availability check as available"
  },
  {
    "name": "CLAUDE_CODE_SKIP_FAST_MODE_ORG_CHECK",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to skip the client-side fast mode availability check"
  },
  {
    "name": "CLAUDE_CODE_SKIP_FOUNDRY_AUTH",
    "type": "boolean",
    "category": "auth",
    "description": "Skip Azure auth for Microsoft Foundry for a proxy injecting its own Authorization header"
  },
  {
    "name": "CLAUDE_CODE_SKIP_MANTLE_AUTH",
    "type": "boolean",
    "category": "auth",
    "description": "Skip AWS authentication for Amazon Bedrock Mantle"
  },
  {
    "name": "CLAUDE_CODE_SKIP_MODEL_ACCESS_MEMORY",
    "type": "boolean",
    "category": "models",
    "description": "Set 1 to stop startup model checks remembering models the account cannot invoke (v2.1.285+)"
  },
  {
    "name": "CLAUDE_CODE_SKIP_PROMPT_HISTORY",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to skip writing prompt history and transcripts to disk"
  },
  {
    "name": "CLAUDE_CODE_SKIP_VERTEX_AUTH",
    "type": "boolean",
    "category": "auth",
    "description": "Skip Google auth for Google Cloud Agent Platform, e.g. behind a gateway"
  },
  {
    "name": "CLAUDE_CODE_STARTUP_FAILURE_RESULTS",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to write a result message naming the startup failure in stream-json mode (v2.1.274+)"
  },
  {
    "name": "CLAUDE_CODE_STOP_HOOK_BLOCK_CAP",
    "type": "number",
    "category": "other",
    "description": "Max consecutive times a Stop or SubagentStop hook can block turn end; 0 disables the cap",
    "default": "8"
  },
  {
    "name": "CLAUDE_CODE_STRICT_INLINE_SHELL_RM_PROMPT",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to flag more uncheckable shell -c scripts for removal prompts (v2.1.299+)"
  },
  {
    "name": "CLAUDE_CODE_SUBAGENT_EFFORT",
    "type": "enum",
    "category": "models",
    "description": "Default effort level for subagents and workflow agents (v2.1.315+)",
    "values": [
      "low",
      "medium",
      "high",
      "xhigh",
      "max"
    ]
  },
  {
    "name": "CLAUDE_CODE_SUBAGENT_HISTORY",
    "type": "boolean",
    "category": "other",
    "description": "Set 0 to remove the /tasks row for reopening ended subagents"
  },
  {
    "name": "CLAUDE_CODE_SUBAGENT_MODEL",
    "type": "string",
    "category": "models",
    "description": "Default model for subagents, teammates and workflow agents with no other model assignment; inherit means unset"
  },
  {
    "name": "CLAUDE_CODE_SUBAGENT_MODEL_FORCE",
    "type": "boolean",
    "category": "models",
    "description": "Set 1 to force one model onto subagents, teammates and workflow agents (v2.1.257+)"
  },
  {
    "name": "CLAUDE_CODE_SUBAGENT_PROMPT_CACHE_TTL",
    "type": "enum",
    "category": "cache",
    "description": "Prompt cache TTL for requests outside the main conversation (v2.1.242+)",
    "values": [
      "5m",
      "1h"
    ]
  },
  {
    "name": "CLAUDE_CODE_SUBPROCESS_ENV_SCRUB",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to strip credentials from environments of Bash, hook and stdio MCP subprocesses"
  },
  {
    "name": "CLAUDE_CODE_SYNC_PLUGIN_INSTALL",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to wait for plugin installation before the first query in non-interactive mode"
  },
  {
    "name": "CLAUDE_CODE_SYNC_PLUGIN_INSTALL_TIMEOUT_MS",
    "type": "number",
    "category": "network",
    "description": "Timeout in ms for synchronous plugin installation; no default, waits until complete"
  },
  {
    "name": "CLAUDE_CODE_SYNC_SKILLS",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to download skills enabled for the claude.ai account; requires claude.ai auth"
  },
  {
    "name": "CLAUDE_CODE_SYNC_SKILLS_INSTALL_TIMEOUT_MS",
    "type": "number",
    "category": "network",
    "description": "Timeout in ms for mid-session skills resync when an Agent SDK app reloads skills",
    "default": "30000"
  },
  {
    "name": "CLAUDE_CODE_SYNC_SKILLS_WAIT_TIMEOUT_MS",
    "type": "number",
    "category": "network",
    "description": "Timeout in ms for the first query to wait for the initial skill list when sync is on",
    "default": "5000"
  },
  {
    "name": "CLAUDE_CODE_SYNTAX_HIGHLIGHT",
    "type": "boolean",
    "category": "other",
    "description": "Set false to disable syntax highlighting in diff output"
  },
  {
    "name": "CLAUDE_CODE_TASK_LIST_ID",
    "type": "string",
    "category": "other",
    "description": "Shared task list ID across multiple Claude Code instances"
  },
  {
    "name": "CLAUDE_CODE_TMPDIR",
    "type": "string",
    "category": "other",
    "description": "Override temp directory for internal temp files; /claude-{uid}/ or /claude/ is appended",
    "default": "/tmp on macOS, os.tmpdir() on Linux and Windows"
  },
  {
    "name": "CLAUDE_CODE_TMUX_TRUECOLOR",
    "type": "boolean",
    "category": "other",
    "description": "Allow 24-bit truecolor in tmux; any non-empty value enables it, including 0",
    "default": "unset (256-color clamp in tmux)"
  },
  {
    "name": "CLAUDE_CODE_TOOL_MEMORY_CGROUP_EXCLUDE",
    "type": "enum",
    "category": "other",
    "description": "Process kinds excluded from the Linux/WSL tool memory cap; comma list",
    "values": [
      "mcp",
      "lsp",
      "none",
      "all-new"
    ]
  },
  {
    "name": "CLAUDE_CODE_TOOL_MEMORY_LIMIT",
    "type": "string",
    "category": "other",
    "description": "Linux/WSL memory cap for Bash, PowerShell and Monitor commands, e.g. 4G; 0 or off disables (v2.1.233+)"
  },
  {
    "name": "CLAUDE_CODE_TRANSCRIPT_LOCAL_GC",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to trim history before compaction in long -p or SDK session transcripts (v2.1.287+)"
  },
  {
    "name": "CLAUDE_CODE_USER_DIALOG_TIMEOUT_MS",
    "type": "number",
    "category": "network",
    "description": "Deadline in ms for dialogs covered by dialogExpiry; 0 or negative disables it"
  },
  {
    "name": "CLAUDE_CODE_USE_ANTHROPIC_AWS",
    "type": "boolean",
    "category": "auth",
    "description": "Set to use Claude Platform on AWS"
  },
  {
    "name": "CLAUDE_CODE_USE_ANTHROPIC_GOOGLE_CLOUD",
    "type": "boolean",
    "category": "auth",
    "description": "Set to use Claude Models on Google Cloud (Anthropic managed)"
  },
  {
    "name": "CLAUDE_CODE_USE_BEDROCK",
    "type": "boolean",
    "category": "auth",
    "description": "Set to use Amazon Bedrock"
  },
  {
    "name": "CLAUDE_CODE_USE_FOUNDRY",
    "type": "boolean",
    "category": "auth",
    "description": "Set to use Microsoft Foundry"
  },
  {
    "name": "CLAUDE_CODE_USE_MANTLE",
    "type": "boolean",
    "category": "auth",
    "description": "Set to use the Amazon Bedrock Mantle endpoint"
  },
  {
    "name": "CLAUDE_CODE_USE_POWERSHELL_TOOL",
    "type": "boolean",
    "category": "auth",
    "description": "Controls the PowerShell tool: 1 enables, 0 disables; enabled by default on Windows without Git Bash"
  },
  {
    "name": "CLAUDE_CODE_USE_VERTEX",
    "type": "boolean",
    "category": "auth",
    "description": "Set to use Google Cloud Agent Platform"
  },
  {
    "name": "CLAUDE_CODE_WARN_DISK_FREE_GIB",
    "type": "number",
    "category": "other",
    "description": "Whole GiB threshold; warns Claude when free disk space in the working directory falls below it (v2.1.304+)"
  },
  {
    "name": "CLAUDE_CODE_WARN_MEMORY_FREE_GIB",
    "type": "number",
    "category": "other",
    "description": "Linux and WSL: whole GiB threshold; warns Claude when available memory falls below it (v2.1.304+)"
  },
  {
    "name": "CLAUDE_CODE_WEBFETCH_CACHE_TTL_MS",
    "type": "number",
    "category": "cache",
    "description": "ms that WebFetch keeps each fetched page cached; read once per launch (v2.1.233+)",
    "default": "900000"
  },
  {
    "name": "CLAUDE_CODE_WEBFETCH_DEADLINE_MS",
    "type": "number",
    "category": "other",
    "description": "Upper bound in ms for a WebFetch page download including redirects; 0 removes the limit (v2.1.268+)",
    "default": "300000"
  },
  {
    "name": "CLAUDE_CODE_WEB_SEARCH_REFILLS_PER_HOUR",
    "type": "number",
    "category": "other",
    "description": "WebSearch calls refilled per hour; 0 turns refill off in non-interactive sessions (v2.1.290+)",
    "default": "100 interactive, 0 non-interactive"
  },
  {
    "name": "CLAUDE_CODE_WORKER_CHECKIN_SCHEDULE",
    "type": "string",
    "category": "other",
    "description": "Comma-separated waits in seconds (1 to 86400) before reminders to check background subagents; needs CLAUDE_AUTO_BACKGROUND_TASKS=1 (v2.1.283+)"
  },
  {
    "name": "CLAUDE_CODE_WORKFLOW_MAX_CONCURRENT_AGENTS",
    "type": "number",
    "category": "other",
    "description": "Agents one workflow run executes at once, from 1 to 256 (v2.1.269+)",
    "default": "16"
  },
  {
    "name": "CLAUDE_CODE_WORKFLOW_PREFIX_STAGGER_MS",
    "type": "number",
    "category": "other",
    "description": "Max ms a workflow agent waits for a same-prefix sibling's first response; 0 disables the wait (v2.1.229+)",
    "default": "5000"
  },
  {
    "name": "CLAUDE_CODE_YOU_SHOULD_KNOW_DEBUG",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to show checks the You should know mod made this session (v2.1.287+)"
  },
  {
    "name": "CLAUDE_EFFORT",
    "type": "enum",
    "category": "models",
    "description": "Set automatically in Bash and hook subprocesses to the current effort level",
    "values": [
      "low",
      "medium",
      "high",
      "xhigh",
      "max"
    ]
  },
  {
    "name": "CLAUDE_ENABLE_BYTE_WATCHDOG",
    "type": "boolean",
    "category": "network",
    "description": "Set 1 to force on, 0 to force off the byte-level streaming idle watchdog"
  },
  {
    "name": "CLAUDE_ENABLE_BYTE_WATCHDOG_BEDROCK",
    "type": "boolean",
    "category": "network",
    "description": "Set 1 to enable the byte-level watchdog on Amazon Bedrock event-stream responses",
    "default": "off"
  },
  {
    "name": "CLAUDE_ENABLE_STREAM_WATCHDOG",
    "type": "boolean",
    "category": "network",
    "description": "Set 0 to force off, 1 to force on the event-level streaming idle watchdog",
    "default": "on for all providers"
  },
  {
    "name": "CLAUDE_ENV_FILE",
    "type": "string",
    "category": "other",
    "description": "Path to a shell script run before each Bash command so its exports apply"
  },
  {
    "name": "CLAUDE_REMOTE_CONTROL_SESSION_NAME_PREFIX",
    "type": "string",
    "category": "other",
    "description": "Prefix for auto-generated Remote Control session names",
    "default": "machine hostname"
  },
  {
    "name": "CLAUDE_STREAM_FIRST_BYTE_TIMEOUT_MS",
    "type": "number",
    "category": "network",
    "description": "Deadline in ms for the first response byte of a streaming request (v2.1.242+)"
  },
  {
    "name": "CLAUDE_STREAM_IDLE_TIMEOUT_MS",
    "type": "number",
    "category": "network",
    "description": "ms before streaming idle watchdogs close a stalled connection; explicit minimum 300000"
  },
  {
    "name": "DEBUG",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 (or true, yes, on) to enable debug mode, same as --debug"
  },
  {
    "name": "DISABLE_AUTOUPDATER",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to disable automatic background updates; manual claude update still works"
  },
  {
    "name": "DISABLE_AUTO_COMPACT",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to disable automatic compaction and idle compaction; /compact still works"
  },
  {
    "name": "DISABLE_COMPACT",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to disable all compaction, including /compact and rewind summarize options"
  },
  {
    "name": "DISABLE_COST_WARNINGS",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to disable cost warning messages"
  },
  {
    "name": "DISABLE_DOCTOR_COMMAND",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to hide the /doctor skill and /checkup alias; claude doctor still runs"
  },
  {
    "name": "DISABLE_ERROR_REPORTING",
    "type": "boolean",
    "category": "telemetry",
    "description": "Any non-empty value opts out of error reporting; 0 or false also opt out"
  },
  {
    "name": "DISABLE_EXTRA_USAGE_COMMAND",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to hide the /usage-credits command"
  },
  {
    "name": "DISABLE_FEEDBACK_COMMAND",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to disable /feedback, /bug and /share reporting (older name DISABLE_BUG_COMMAND also accepted)"
  },
  {
    "name": "DISABLE_GROWTHBOOK",
    "type": "boolean",
    "category": "telemetry",
    "description": "Set 1 to turn off feature-flag fetching; older name, superseded by CLAUDE_CODE_DISABLE_FEATURE_FLAGS"
  },
  {
    "name": "DISABLE_INSTALLATION_CHECKS",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to disable installation location warnings"
  },
  {
    "name": "DISABLE_INSTALL_GITHUB_APP_COMMAND",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to hide the /install-github-app command"
  },
  {
    "name": "DISABLE_INTERLEAVED_THINKING",
    "type": "boolean",
    "category": "models",
    "description": "Set 1 to stop sending the interleaved-thinking beta header"
  },
  {
    "name": "DISABLE_LOGIN_COMMAND",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to hide the /login command when auth is handled externally"
  },
  {
    "name": "DISABLE_LOGOUT_COMMAND",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to hide the /logout command"
  },
  {
    "name": "DISABLE_PROMPT_CACHING",
    "type": "boolean",
    "category": "cache",
    "description": "Set 1 to disable prompt caching for all models; overrides per-model settings"
  },
  {
    "name": "DISABLE_PROMPT_CACHING_FABLE",
    "type": "boolean",
    "category": "cache",
    "description": "Set 1 to disable prompt caching for Fable models"
  },
  {
    "name": "DISABLE_PROMPT_CACHING_HAIKU",
    "type": "boolean",
    "category": "cache",
    "description": "Set 1 to disable prompt caching for the default Haiku model"
  },
  {
    "name": "DISABLE_PROMPT_CACHING_OPUS",
    "type": "boolean",
    "category": "cache",
    "description": "Set 1 to disable prompt caching for the default Opus model"
  },
  {
    "name": "DISABLE_PROMPT_CACHING_SONNET",
    "type": "boolean",
    "category": "cache",
    "description": "Set 1 to disable prompt caching for the default Sonnet model"
  },
  {
    "name": "DISABLE_TELEMETRY",
    "type": "boolean",
    "category": "telemetry",
    "description": "Any non-empty value opts out of telemetry and feature-flag fetching; 0 or false also opt out"
  },
  {
    "name": "DISABLE_UPDATES",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to block all updates including manual claude update and claude install"
  },
  {
    "name": "DISABLE_UPGRADE_COMMAND",
    "type": "boolean",
    "category": "disable",
    "description": "Set 1 to hide the /upgrade command"
  },
  {
    "name": "DO_NOT_TRACK",
    "type": "boolean",
    "category": "telemetry",
    "description": "Set 1 to opt out of telemetry and feature-flag fetching, like DISABLE_TELEMETRY; 0 leaves it on"
  },
  {
    "name": "ENABLE_BETA_TRACING_DETAILED",
    "type": "boolean",
    "category": "telemetry",
    "description": "Set 1 with BETA_TRACING_ENDPOINT to enable detailed beta tracing with content attributes"
  },
  {
    "name": "ENABLE_CLAUDEAI_MCP_SERVERS",
    "type": "boolean",
    "category": "mcp",
    "description": "Set false to stop fetching claude.ai MCP servers; enabled by default for logged-in users"
  },
  {
    "name": "ENABLE_PROMPT_CACHING_1H",
    "type": "boolean",
    "category": "cache",
    "description": "Set 1 to request a 1-hour prompt cache TTL instead of 5 minutes"
  },
  {
    "name": "ENABLE_PROMPT_CACHING_1H_BEDROCK",
    "type": "boolean",
    "category": "cache",
    "description": "Deprecated; use ENABLE_PROMPT_CACHING_1H instead"
  },
  {
    "name": "ENABLE_TOOL_SEARCH",
    "type": "enum",
    "category": "other",
    "description": "Controls MCP tool search: defers tools by default; auto sets threshold; false loads all upfront",
    "values": [
      "true",
      "auto",
      "false"
    ],
    "default": "true (defer)"
  },
  {
    "name": "FORCE_AUTOUPDATE_PLUGINS",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to force plugin auto-updates even when DISABLE_AUTOUPDATER is set"
  },
  {
    "name": "FORCE_HYPERLINK",
    "type": "boolean",
    "category": "other",
    "description": "Set 1 to enable clickable OSC 8 hyperlinks when terminal support is not auto-detected; 0 renders plain text"
  },
  {
    "name": "FORCE_PROMPT_CACHING_5M",
    "type": "boolean",
    "category": "cache",
    "description": "Set 1 to force the 5-minute cache TTL, overriding 1-hour TTL settings"
  },
  {
    "name": "HTTP_PROXY",
    "type": "string",
    "category": "network",
    "description": "HTTP proxy server for network connections"
  },
  {
    "name": "HTTPS_PROXY",
    "type": "string",
    "category": "network",
    "description": "HTTPS proxy server for network connections"
  },
  {
    "name": "IS_DEMO",
    "type": "boolean",
    "category": "other",
    "description": "Any non-empty value enables demo mode: hides email and org, skips onboarding; 0 or false also enable it"
  },
  {
    "name": "MAX_MCP_OUTPUT_TOKENS",
    "type": "number",
    "category": "mcp",
    "description": "Max tokens in MCP tool responses; a warning shows above 10,000",
    "default": "25000"
  },
  {
    "name": "MAX_STRUCTURED_OUTPUT_RETRIES",
    "type": "number",
    "category": "network",
    "description": "Attempts allowed when structured output fails --json-schema validation with -p",
    "default": "5"
  },
  {
    "name": "MAX_THINKING_TOKENS",
    "type": "number",
    "category": "models",
    "description": "Fixed token budget for extended thinking; capped below max output tokens, minimum 1024; 0 disables thinking on Anthropic API"
  },
  {
    "name": "MCP_CLIENT_SECRET",
    "type": "secret",
    "category": "auth",
    "description": "OAuth client secret for MCP servers with pre-configured credentials"
  },
  {
    "name": "MCP_CONNECTION_NONBLOCKING",
    "type": "boolean",
    "category": "mcp",
    "description": "Set 0 to make startup wait for MCP servers to connect before the first query",
    "default": "non-blocking"
  },
  {
    "name": "MCP_CONNECT_TIMEOUT_MS",
    "type": "number",
    "category": "mcp",
    "description": "How long blocking MCP startup waits for the connection batch before snapshotting tools",
    "default": "5000"
  },
  {
    "name": "MCP_DISCOVERY_CACHE",
    "type": "boolean",
    "category": "mcp",
    "description": "Set 1 to turn the MCP discovery cache on, 0 to keep it off (v2.1.221+ cached status)",
    "default": "off unless rollout enables it"
  },
  {
    "name": "MCP_DISCOVERY_CACHE_MAX_STALE_S",
    "type": "number",
    "category": "mcp",
    "description": "Max age in seconds of a discovery-cache entry before it is discarded; capped at 7 days",
    "default": "14400"
  },
  {
    "name": "MCP_DISCOVERY_CACHE_STRIKES",
    "type": "number",
    "category": "mcp",
    "description": "Failed background refreshes in a row allowed before a cache entry is discarded (v2.1.238+)",
    "default": "1"
  },
  {
    "name": "MCP_DISCOVERY_CACHE_TTL_S",
    "type": "number",
    "category": "mcp",
    "description": "Seconds a discovery-cache entry is used without refreshing",
    "default": "900"
  },
  {
    "name": "MCP_OAUTH_CALLBACK_PORT",
    "type": "number",
    "category": "auth",
    "description": "Fixed port for the OAuth redirect callback when adding a pre-configured MCP server"
  },
  {
    "name": "MCP_PROTOCOL_NEGOTIATION",
    "type": "enum",
    "category": "mcp",
    "description": "On the v2 MCP runtime: legacy keeps the earlier handshake, auto probes supporting servers (v2.1.221+)",
    "values": [
      "legacy",
      "auto"
    ]
  },
  {
    "name": "MCP_REMOTE_SERVER_CONNECTION_BATCH_SIZE",
    "type": "number",
    "category": "mcp",
    "description": "Max remote HTTP/SSE MCP servers connected in parallel at startup",
    "default": "20"
  },
  {
    "name": "MCP_SDK_GENERATION",
    "type": "enum",
    "category": "mcp",
    "description": "Pins the MCP client runtime: v1 (SDK 1.x) or v2 (SDK 2.0) (v2.1.218+)",
    "values": [
      "v1",
      "v2"
    ],
    "default": "v2"
  },
  {
    "name": "MCP_SERVER_CONNECTION_BATCH_SIZE",
    "type": "number",
    "category": "mcp",
    "description": "Max local stdio MCP servers connected in parallel at startup",
    "default": "3"
  },
  {
    "name": "MCP_TIMEOUT",
    "type": "number",
    "category": "mcp",
    "description": "Timeout in ms for MCP server startup",
    "default": "30000"
  },
  {
    "name": "MCP_TOOL_TIMEOUT",
    "type": "number",
    "category": "mcp",
    "description": "Timeout in ms for MCP tool execution; HTTP, SSE and connector requests also have a 60 s per-request limit",
    "default": "100000000"
  },
  {
    "name": "NO_PROXY",
    "type": "string",
    "category": "network",
    "description": "Domains and IPs that bypass the proxy"
  },
  {
    "name": "OTEL_ATTRIBUTE_VALUE_LENGTH_LIMIT",
    "type": "number",
    "category": "telemetry",
    "description": "Standard OTel attribute value length limit; caps content attributes (v2.1.214+)"
  },
  {
    "name": "OTEL_LOG_ASSISTANT_RESPONSES",
    "type": "boolean",
    "category": "telemetry",
    "description": "Set 1 to include model response text in assistant_response log events; 0 keeps them redacted (v2.1.193+)",
    "default": "follows OTEL_LOG_USER_PROMPTS"
  },
  {
    "name": "OTEL_LOG_MANAGED_SETTINGS",
    "type": "boolean",
    "category": "telemetry",
    "description": "Set 1 to add redacted managed settings and SHA-256 digest to managed_settings_resolved events (v2.1.274+)",
    "default": "off"
  },
  {
    "name": "OTEL_LOG_RAW_API_BODIES",
    "type": "enum",
    "category": "telemetry",
    "description": "Emit Messages API request and response JSON as log events; file:<dir> writes untruncated bodies to disk",
    "values": [
      "1"
    ],
    "default": "disabled"
  },
  {
    "name": "OTEL_LOG_TOOL_CONTENT",
    "type": "boolean",
    "category": "telemetry",
    "description": "Set 1 to include tool content in the tool.output span event; requires tracing",
    "default": "off"
  },
  {
    "name": "OTEL_LOG_TOOL_DETAILS",
    "type": "boolean",
    "category": "telemetry",
    "description": "Set 1 to include tool arguments, MCP server names, error strings and similar details in telemetry",
    "default": "off"
  },
  {
    "name": "OTEL_LOG_USER_PROMPTS",
    "type": "boolean",
    "category": "telemetry",
    "description": "Set 1 to include user prompt text in OpenTelemetry traces and logs",
    "default": "off (prompts redacted)"
  },
  {
    "name": "OTEL_METRICS_INCLUDE_ACCOUNT_UUID",
    "type": "boolean",
    "category": "telemetry",
    "description": "Set false to exclude account UUID from metric and event attributes",
    "default": "included"
  },
  {
    "name": "OTEL_METRICS_INCLUDE_ENTRYPOINT",
    "type": "boolean",
    "category": "telemetry",
    "description": "Set true to include the session entrypoint in metric and event attributes (v2.1.152+)",
    "default": "excluded"
  },
  {
    "name": "OTEL_METRICS_INCLUDE_REPOSITORY",
    "type": "boolean",
    "category": "telemetry",
    "description": "Set true to tag metrics and events with vcs.* repository attributes (v2.1.269+)",
    "default": "excluded"
  },
  {
    "name": "OTEL_METRICS_INCLUDE_RESOURCE_ATTRIBUTES",
    "type": "boolean",
    "category": "telemetry",
    "description": "Set false to exclude OTEL_RESOURCE_ATTRIBUTES keys from metric labels (v2.1.161+)",
    "default": "included"
  },
  {
    "name": "OTEL_METRICS_INCLUDE_SESSION_ID",
    "type": "boolean",
    "category": "telemetry",
    "description": "Set false to exclude session ID from metric and event attributes",
    "default": "included"
  },
  {
    "name": "OTEL_METRICS_INCLUDE_VERSION",
    "type": "boolean",
    "category": "telemetry",
    "description": "Set true to include the Claude Code version in metric and event attributes",
    "default": "excluded"
  },
  {
    "name": "OTEL_RESOURCE_INCLUDE_HOST",
    "type": "boolean",
    "category": "telemetry",
    "description": "Set 1 to add host.name and host.id resource attributes (v2.1.326+)",
    "default": "excluded"
  },
  {
    "name": "SLASH_COMMAND_TOOL_CHAR_BUDGET",
    "type": "number",
    "category": "other",
    "description": "Character budget for skill metadata shown to the Skill tool",
    "default": "1% of context window, fallback 8000"
  },
  {
    "name": "USE_BUILTIN_RIPGREP",
    "type": "boolean",
    "category": "other",
    "description": "Set 0 to use a system-installed rg instead of the bundled one"
  },
  {
    "name": "VERTEX_REGION_CLAUDE_3_5_HAIKU",
    "type": "string",
    "category": "other",
    "description": "Override Google Cloud Agent Platform region for Claude 3.5 Haiku"
  },
  {
    "name": "VERTEX_REGION_CLAUDE_3_5_SONNET",
    "type": "string",
    "category": "other",
    "description": "Override Google Cloud Agent Platform region for Claude 3.5 Sonnet"
  },
  {
    "name": "VERTEX_REGION_CLAUDE_3_7_SONNET",
    "type": "string",
    "category": "other",
    "description": "Override Google Cloud Agent Platform region for Claude 3.7 Sonnet"
  },
  {
    "name": "VERTEX_REGION_CLAUDE_4_0_OPUS",
    "type": "string",
    "category": "other",
    "description": "Override Google Cloud Agent Platform region for Claude Opus 4"
  },
  {
    "name": "VERTEX_REGION_CLAUDE_4_0_SONNET",
    "type": "string",
    "category": "other",
    "description": "Override Google Cloud Agent Platform region for Claude Sonnet 4"
  },
  {
    "name": "VERTEX_REGION_CLAUDE_4_1_OPUS",
    "type": "string",
    "category": "other",
    "description": "Override Google Cloud Agent Platform region for Claude Opus 4.1"
  },
  {
    "name": "VERTEX_REGION_CLAUDE_4_5_OPUS",
    "type": "string",
    "category": "other",
    "description": "Override Google Cloud Agent Platform region for Claude Opus 4.5"
  },
  {
    "name": "VERTEX_REGION_CLAUDE_4_5_SONNET",
    "type": "string",
    "category": "other",
    "description": "Override Google Cloud Agent Platform region for Claude Sonnet 4.5"
  },
  {
    "name": "VERTEX_REGION_CLAUDE_4_6_OPUS",
    "type": "string",
    "category": "other",
    "description": "Override Google Cloud Agent Platform region for Claude Opus 4.6"
  },
  {
    "name": "VERTEX_REGION_CLAUDE_4_6_SONNET",
    "type": "string",
    "category": "other",
    "description": "Override Google Cloud Agent Platform region for Claude Sonnet 4.6"
  },
  {
    "name": "VERTEX_REGION_CLAUDE_4_7_OPUS",
    "type": "string",
    "category": "other",
    "description": "Override Google Cloud Agent Platform region for Claude Opus 4.7"
  },
  {
    "name": "VERTEX_REGION_CLAUDE_4_8_OPUS",
    "type": "string",
    "category": "other",
    "description": "Override Google Cloud Agent Platform region for Claude Opus 4.8"
  },
  {
    "name": "VERTEX_REGION_CLAUDE_5_5_OPUS",
    "type": "string",
    "category": "other",
    "description": "Override Google Cloud Agent Platform region for Claude Opus 5.5 (v2.1.280+)"
  },
  {
    "name": "VERTEX_REGION_CLAUDE_5_5_SONNET",
    "type": "string",
    "category": "other",
    "description": "Override Google Cloud Agent Platform region for Claude Sonnet 5.5 (v2.1.284+)"
  },
  {
    "name": "VERTEX_REGION_CLAUDE_5_OPUS",
    "type": "string",
    "category": "other",
    "description": "Override Google Cloud Agent Platform region for Claude Opus 5"
  },
  {
    "name": "VERTEX_REGION_CLAUDE_5_SONNET",
    "type": "string",
    "category": "other",
    "description": "Override Google Cloud Agent Platform region for Claude Sonnet 5"
  },
  {
    "name": "VERTEX_REGION_CLAUDE_FABLE_5",
    "type": "string",
    "category": "other",
    "description": "Override Google Cloud Agent Platform region for Claude Fable 5"
  },
  {
    "name": "VERTEX_REGION_CLAUDE_FABLE_5_1",
    "type": "string",
    "category": "other",
    "description": "Override Google Cloud Agent Platform region for Claude Fable 5.1 (v2.1.257+)"
  },
  {
    "name": "VERTEX_REGION_CLAUDE_FABLE_5_2",
    "type": "string",
    "category": "other",
    "description": "Override Google Cloud Agent Platform region for Claude Fable 5.2 (v2.1.321+)"
  },
  {
    "name": "VERTEX_REGION_CLAUDE_HAIKU_4_5",
    "type": "string",
    "category": "other",
    "description": "Override Google Cloud Agent Platform region for Claude Haiku 4.5"
  },
  {
    "name": "VERTEX_REGION_CLAUDE_HAIKU_5_5",
    "type": "string",
    "category": "other",
    "description": "Override Google Cloud Agent Platform region for Claude Haiku 5.5 (v2.1.293+)"
  },
  {
    "name": "OTEL_METRICS_EXPORTER",
    "type": "string",
    "category": "telemetry",
    "description": "Standard OTel exporter variable named in prose only; supported, see Monitoring page"
  },
  {
    "name": "OTEL_LOGS_EXPORTER",
    "type": "string",
    "category": "telemetry",
    "description": "Standard OTel exporter variable named in prose only; supported, see Monitoring page"
  },
  {
    "name": "OTEL_EXPORTER_OTLP_ENDPOINT",
    "type": "string",
    "category": "telemetry",
    "description": "Standard OTel exporter variable named in prose only; supported, see Monitoring page"
  },
  {
    "name": "OTEL_EXPORTER_OTLP_PROTOCOL",
    "type": "string",
    "category": "telemetry",
    "description": "Standard OTel exporter variable named in prose only; supported, see Monitoring page"
  },
  {
    "name": "OTEL_EXPORTER_OTLP_HEADERS",
    "type": "string",
    "category": "telemetry",
    "description": "Standard OTel exporter variable named in prose only; supported, see Monitoring page"
  },
  {
    "name": "OTEL_METRIC_EXPORT_INTERVAL",
    "type": "number",
    "category": "telemetry",
    "description": "Standard OTel export interval variable named in prose only; applies from project and local settings"
  },
  {
    "name": "OTEL_RESOURCE_ATTRIBUTES",
    "type": "string",
    "category": "telemetry",
    "description": "Standard OTel resource attributes variable named in prose only; applies from project and local settings"
  }
];

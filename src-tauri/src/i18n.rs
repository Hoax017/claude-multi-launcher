//! Native UI strings (System Tray menu and tooltip) in the languages offered
//! by the frontend. The React UI has its own dictionaries in `src/i18n/`.

pub const DEFAULT_LANGUAGE: &str = "en";

/// Language codes accepted in `AppSettings::language`, same as the frontend.
pub const SUPPORTED_LANGUAGES: &[&str] = &[
    "en", "zh-CN", "hi", "es", "fr", "ar", "bn", "pt-BR", "ru", "ur",
];

/// Returns a supported language code, falling back to English.
pub fn normalize_language(code: &str) -> &'static str {
    SUPPORTED_LANGUAGES
        .iter()
        .copied()
        .find(|c| c.eq_ignore_ascii_case(code))
        .unwrap_or(DEFAULT_LANGUAGE)
}

/// Strings used by the native tray menu and tooltip.
pub struct TrayStrings {
    pub open_manager: &'static str,
    pub no_profiles: &'static str,
    pub switch_next: &'static str,
    pub quit: &'static str,
    pub running: &'static str,
    pub stopped: &'static str,
    pub usage_unknown: &'static str,
    pub five_hours: &'static str,
    pub seven_days: &'static str,
}

const EN: TrayStrings = TrayStrings {
    open_manager: "Show manager",
    no_profiles: "No profiles configured",
    switch_next: "Switch to next profile",
    quit: "Quit",
    running: "Open",
    stopped: "Closed",
    usage_unknown: "usage unknown",
    five_hours: "5h",
    seven_days: "7d",
};

const ZH_CN: TrayStrings = TrayStrings {
    open_manager: "显示管理器",
    no_profiles: "尚未配置任何配置文件",
    switch_next: "切换到下一个配置文件",
    quit: "退出",
    running: "已打开",
    stopped: "已关闭",
    usage_unknown: "用量未知",
    five_hours: "5 小时",
    seven_days: "7 天",
};

const HI: TrayStrings = TrayStrings {
    open_manager: "प्रबंधक दिखाएँ",
    no_profiles: "कोई प्रोफ़ाइल कॉन्फ़िगर नहीं है",
    switch_next: "अगली प्रोफ़ाइल पर जाएँ",
    quit: "बाहर निकलें",
    running: "खुला",
    stopped: "बंद",
    usage_unknown: "उपयोग अज्ञात",
    five_hours: "5 घं",
    seven_days: "7 दिन",
};

const ES: TrayStrings = TrayStrings {
    open_manager: "Mostrar el gestor",
    no_profiles: "No hay perfiles configurados",
    switch_next: "Cambiar al siguiente perfil",
    quit: "Salir",
    running: "Abierto",
    stopped: "Cerrado",
    usage_unknown: "uso desconocido",
    five_hours: "5 h",
    seven_days: "7 d",
};

const FR: TrayStrings = TrayStrings {
    open_manager: "Afficher le gestionnaire",
    no_profiles: "Aucun profil configuré",
    switch_next: "Basculer vers le profil suivant",
    quit: "Quitter",
    running: "Ouvert",
    stopped: "Fermé",
    usage_unknown: "usage inconnu",
    five_hours: "5 h",
    seven_days: "7 j",
};

const AR: TrayStrings = TrayStrings {
    open_manager: "عرض المدير",
    no_profiles: "لا توجد ملفات شخصية مُعدّة",
    switch_next: "التبديل إلى الملف الشخصي التالي",
    quit: "إنهاء",
    running: "مفتوح",
    stopped: "مغلق",
    usage_unknown: "الاستخدام غير معروف",
    five_hours: "5 س",
    seven_days: "7 أيام",
};

const BN: TrayStrings = TrayStrings {
    open_manager: "ম্যানেজার দেখান",
    no_profiles: "কোনো প্রোফাইল কনফিগার করা নেই",
    switch_next: "পরবর্তী প্রোফাইলে যান",
    quit: "প্রস্থান",
    running: "খোলা",
    stopped: "বন্ধ",
    usage_unknown: "ব্যবহার অজানা",
    five_hours: "5 ঘ",
    seven_days: "7 দিন",
};

const PT_BR: TrayStrings = TrayStrings {
    open_manager: "Mostrar o gerenciador",
    no_profiles: "Nenhum perfil configurado",
    switch_next: "Alternar para o próximo perfil",
    quit: "Sair",
    running: "Aberto",
    stopped: "Fechado",
    usage_unknown: "uso desconhecido",
    five_hours: "5 h",
    seven_days: "7 d",
};

const RU: TrayStrings = TrayStrings {
    open_manager: "Открыть менеджер",
    no_profiles: "Нет настроенных профилей",
    switch_next: "Переключиться на следующий профиль",
    quit: "Выйти",
    running: "Открыт",
    stopped: "Закрыт",
    usage_unknown: "использование неизвестно",
    five_hours: "5 ч",
    seven_days: "7 д",
};

const UR: TrayStrings = TrayStrings {
    open_manager: "منیجر دکھائیں",
    no_profiles: "کوئی پروفائل ترتیب نہیں دی گئی",
    switch_next: "اگلی پروفائل پر جائیں",
    quit: "باہر نکلیں",
    running: "کھلا",
    stopped: "بند",
    usage_unknown: "استعمال نامعلوم",
    five_hours: "5 گھنٹے",
    seven_days: "7 دن",
};

/// Tray strings for a language code (unknown codes fall back to English).
pub fn tray_strings(code: &str) -> &'static TrayStrings {
    match normalize_language(code) {
        "zh-CN" => &ZH_CN,
        "hi" => &HI,
        "es" => &ES,
        "fr" => &FR,
        "ar" => &AR,
        "bn" => &BN,
        "pt-BR" => &PT_BR,
        "ru" => &RU,
        "ur" => &UR,
        _ => &EN,
    }
}

/// Strings of the `claude-launcher` terminal command (see `crate::cli`).
/// Placeholders such as `{name}` are replaced by the caller.
pub struct CliStrings {
    pub help: &'static str,
    pub see_help: &'static str,
    pub unknown_command: &'static str,
    pub unknown_option: &'static str,
    pub unexpected_argument: &'static str,
    pub missing_profile_name: &'static str,
    pub profile_not_found: &'static str,
    pub ambiguous_profile: &'static str,
    pub available_profiles: &'static str,
    pub no_profiles: &'static str,
    pub cli_not_found: &'static str,
    pub sync_failed: &'static str,
    pub starting: &'static str,
    pub launch_failed: &'static str,
    pub load_failed: &'static str,
    pub status_desktop: &'static str,
    pub status_cli: &'static str,
    pub status_closed: &'static str,
    pub five_hours: &'static str,
    pub seven_days: &'static str,
    pub path_added: &'static str,
    pub path_already: &'static str,
    pub path_removed: &'static str,
    pub path_not_present: &'static str,
    pub path_status_on: &'static str,
    pub path_status_off: &'static str,
    pub path_hint_local_bin: &'static str,
    pub tui_folder: &'static str,
    pub tui_theme: &'static str,
    pub tui_bars: &'static str,
    /// Names shown for `cli::theme::THEMES`, in the same order.
    pub theme_names: [&'static str; 5],
    /// Names shown for `cli::bars::STYLES`, in the same order.
    pub bar_names: [&'static str; 5],
    pub unknown_theme: &'static str,
    pub unknown_bars: &'static str,
    pub save_appearance_failed: &'static str,
    pub tui_new_profile: &'static str,
    pub tui_empty: &'static str,
    pub tui_keys: &'static str,
    pub tui_created: &'static str,
    pub form_title: &'static str,
    pub form_name: &'static str,
    pub form_color: &'static str,
    pub form_custom: &'static str,
    pub form_env: &'static str,
    pub form_env_placeholder: &'static str,
    pub form_apply_desktop: &'static str,
    pub form_keys: &'static str,
    pub err_name: &'static str,
    pub err_color: &'static str,
    pub err_env_syntax: &'static str,
    pub err_env_name: &'static str,
}

const CLI_EN: CliStrings = CliStrings {
    help: "Start Claude Code (CLI) with a Claude Launcher profile, in the current folder.

Usage:
  claude-launcher                       Interactive menu: pick or create a profile
  claude-launcher start <profile>       Start Claude Code with this profile
  claude-launcher start <profile> -- <claude arguments>
  claude-launcher list [--json]         List the profiles
  claude-launcher path install          Add this command to your PATH
  claude-launcher path uninstall        Remove it from your PATH
  claude-launcher path status           Show whether it is in your PATH
  claude-launcher --help                Show this help
  claude-launcher --version             Show the version

Display options (this run only, any command):
  --theme <name>   classic, plain, contrast, claude, mono
  --bars <name>    blocks, thin, precise, dots, brackets
In the menu, t and b switch theme and usage bars; the choice is remembered.

The profile is matched by name (case-insensitive, quotes optional for names
with spaces) or by id. Claude Code runs in this terminal; its exit code is
returned.",
    see_help: "Run `claude-launcher --help` for usage.",
    unknown_command: "Unknown command: {arg}",
    unknown_option: "Unknown option: {arg}",
    unexpected_argument: "Unexpected argument: {arg}",
    missing_profile_name: "Missing profile name. Usage: claude-launcher start <profile>",
    profile_not_found: "Profile not found: {name}",
    ambiguous_profile: "Several profiles match \"{name}\":",
    available_profiles: "Available profiles:",
    no_profiles: "No profile yet. Run `claude-launcher` to create one.",
    cli_not_found: "Claude Code (CLI) not found in PATH. Install Claude Code and try again.",
    sync_failed: "Could not sync the configuration from the master profile: {error}",
    starting: "Starting Claude Code with profile \"{name}\" in {dir}",
    launch_failed: "Could not start Claude Code: {error}",
    load_failed: "Could not read the launcher profiles: {error}",
    status_desktop: "Desktop open",
    status_cli: "CLI open",
    status_closed: "closed",
    five_hours: "5h",
    seven_days: "7d",
    path_added: "Added {dir} to your PATH. Open a new terminal to use claude-launcher.",
    path_already: "claude-launcher is already in your PATH ({dir}).",
    path_removed: "Removed {dir} from your PATH.",
    path_not_present: "claude-launcher was not in your PATH.",
    path_status_on: "claude-launcher is in your PATH ({dir}).",
    path_status_off: "claude-launcher is not in your PATH. Run `claude-launcher path install`.",
    path_hint_local_bin: "Note: {dir} is not in your PATH. Add it to your shell profile.",
    tui_folder: "Folder",
    tui_theme: "Theme",
    tui_bars: "Bars",
    theme_names: ["Classic", "Plain", "High contrast", "Claude", "Monochrome"],
    bar_names: ["Blocks", "Thin", "Precise", "Dots", "Brackets"],
    unknown_theme: "Unknown theme: {arg}. Themes: {names}",
    unknown_bars: "Unknown bar style: {arg}. Styles: {names}",
    save_appearance_failed: "Could not save the display choice: {error}",
    tui_new_profile: "+ New profile",
    tui_empty: "No profile yet: create one below.",
    tui_keys: "↑↓ select · Enter start · n new · r refresh · t theme · b bars · q quit",
    tui_created: "Profile \"{name}\" created. Press Enter to start Claude Code.",
    form_title: "New profile",
    form_name: "Name",
    form_color: "Color",
    form_custom: "custom",
    form_env: "Environment",
    form_env_placeholder: "KEY=value; KEY2=value (optional)",
    form_apply_desktop: "Also apply the variables to Claude Desktop",
    form_keys: "Tab next field · ←→ color · Space toggle · Enter create · Esc cancel",
    err_name: "Profile name cannot be empty.",
    err_color: "Invalid color: expected #RRGGBB.",
    err_env_syntax: "Expected KEY=value: \"{entry}\"",
    err_env_name: "Invalid or reserved environment variable name: \"{name}\"",
};

const CLI_FR: CliStrings = CliStrings {
    help: "Démarre Claude Code (CLI) avec un profil de Claude Launcher, dans le dossier courant.

Utilisation :
  claude-launcher                       Menu interactif : choisir ou créer un profil
  claude-launcher start <profil>        Démarrer Claude Code avec ce profil
  claude-launcher start <profil> -- <arguments de claude>
  claude-launcher list [--json]         Lister les profils
  claude-launcher path install          Ajouter cette commande au PATH
  claude-launcher path uninstall        La retirer du PATH
  claude-launcher path status           Indiquer si elle est dans le PATH
  claude-launcher --help                Afficher cette aide
  claude-launcher --version             Afficher la version

Options d'affichage (pour cette exécution seulement, avec toute commande) :
  --theme <nom>    classique, sobre, contraste-eleve, claude, monochrome
  --bars <nom>     blocs, fines, precises, points, crochets
Dans le menu, t et b changent le thème et les barres d'usage ; le choix est
retenu.

Le profil est trouvé par son nom (sans tenir compte de la casse, guillemets
facultatifs pour les noms avec espaces) ou par son identifiant. Claude Code
tourne dans ce terminal ; son code de sortie est renvoyé.",
    see_help: "Lancez `claude-launcher --help` pour l'aide.",
    unknown_command: "Commande inconnue : {arg}",
    unknown_option: "Option inconnue : {arg}",
    unexpected_argument: "Argument inattendu : {arg}",
    missing_profile_name: "Nom de profil manquant. Utilisation : claude-launcher start <profil>",
    profile_not_found: "Profil introuvable : {name}",
    ambiguous_profile: "Plusieurs profils correspondent à « {name} » :",
    available_profiles: "Profils disponibles :",
    no_profiles: "Aucun profil pour l'instant. Lancez `claude-launcher` pour en créer un.",
    cli_not_found: "Claude Code (CLI) introuvable dans le PATH. Installez Claude Code puis réessayez.",
    sync_failed: "Impossible de synchroniser la configuration depuis le profil maître : {error}",
    starting: "Démarrage de Claude Code avec le profil « {name} » dans {dir}",
    launch_failed: "Impossible de démarrer Claude Code : {error}",
    load_failed: "Impossible de lire les profils du launcher : {error}",
    status_desktop: "Desktop ouvert",
    status_cli: "CLI ouverte",
    status_closed: "fermé",
    five_hours: "5 h",
    seven_days: "7 j",
    path_added: "{dir} ajouté au PATH. Ouvrez un nouveau terminal pour utiliser claude-launcher.",
    path_already: "claude-launcher est déjà dans le PATH ({dir}).",
    path_removed: "{dir} retiré du PATH.",
    path_not_present: "claude-launcher n'était pas dans le PATH.",
    path_status_on: "claude-launcher est dans le PATH ({dir}).",
    path_status_off: "claude-launcher n'est pas dans le PATH. Lancez `claude-launcher path install`.",
    path_hint_local_bin: "Remarque : {dir} n'est pas dans le PATH. Ajoutez-le au profil de votre shell.",
    tui_folder: "Dossier",
    tui_theme: "Thème",
    tui_bars: "Barres",
    theme_names: ["Classique", "Sobre", "Contraste élevé", "Claude", "Monochrome"],
    bar_names: ["Blocs", "Fines", "Précises", "Points", "Crochets"],
    unknown_theme: "Thème inconnu : {arg}. Thèmes : {names}",
    unknown_bars: "Style de barres inconnu : {arg}. Styles : {names}",
    save_appearance_failed: "Impossible d'enregistrer le choix d'affichage : {error}",
    tui_new_profile: "+ Nouveau profil",
    tui_empty: "Aucun profil pour l'instant : créez-en un ci-dessous.",
    tui_keys: "↑↓ choisir · Entrée lancer · n nouveau · r actualiser · t thème · b barres · q quitter",
    tui_created: "Profil « {name} » créé. Entrée pour démarrer Claude Code.",
    form_title: "Nouveau profil",
    form_name: "Nom",
    form_color: "Couleur",
    form_custom: "perso",
    form_env: "Variables",
    form_env_placeholder: "CLE=valeur; CLE2=valeur (facultatif)",
    form_apply_desktop: "Appliquer aussi les variables à Claude Desktop",
    form_keys: "Tab champ suivant · ←→ couleur · Espace cocher · Entrée créer · Échap annuler",
    err_name: "Le nom du profil ne peut pas être vide.",
    err_color: "Couleur invalide : format attendu #RRGGBB.",
    err_env_syntax: "Format attendu CLE=valeur : « {entry} »",
    err_env_name: "Nom de variable d'environnement invalide ou réservé : « {name} »",
};

/// Terminal command strings for a language code. French and English are
/// translated; other languages use English.
pub fn cli_strings(code: &str) -> &'static CliStrings {
    match normalize_language(code) {
        "fr" => &CLI_FR,
        _ => &CLI_EN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_language_codes() {
        assert_eq!(normalize_language("fr"), "fr");
        assert_eq!(normalize_language("pt-br"), "pt-BR");
        assert_eq!(normalize_language(""), "en");
        assert_eq!(normalize_language("xx"), "en");
    }

    #[test]
    fn cli_strings_exist_in_french_and_english() {
        let fr = cli_strings("fr");
        let en = cli_strings("en");
        assert_ne!(fr.help, en.help);
        assert_ne!(fr.profile_not_found, en.profile_not_found);
        assert!(fr.profile_not_found.contains("{name}"));
        assert!(en.profile_not_found.contains("{name}"));
        // Other languages fall back to English.
        assert_eq!(cli_strings("ru").help, en.help);
    }

    #[test]
    fn every_supported_language_has_tray_strings() {
        for code in SUPPORTED_LANGUAGES {
            let s = tray_strings(code);
            assert!(!s.quit.is_empty());
            if *code != "en" {
                assert_ne!(s.open_manager, EN.open_manager, "{code} not translated");
            }
        }
    }
}

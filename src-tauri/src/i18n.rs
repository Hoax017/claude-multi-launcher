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

// SPDX-License-Identifier: GPL-2.0-only
//! 9-language localization (`zh`, `zh-Hant`, `en`, `fr`, `es`, `ko`, `ja`, `ru`, `uk`)
//! and Crowdin `en.json` source export, mirroring `app/NekoDrop.Core/Localization/L10n.cs`.

use crate::l10n_strings::STRINGS;
use regex::Regex;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Display;
use std::fs;
use std::io;
use std::path::Path;
use std::sync::{OnceLock, RwLock};

pub const SUPPORTED_LOCALES: &[(&str, &str)] = &[
    ("en", "en-US"),
    ("zh", "zh-CN"),
    ("zh-Hant", "zh-TW"),
    ("fr", "fr-FR"),
    ("es", "es-ES"),
    ("ko", "ko-KR"),
    ("ja", "ja-JP"),
    ("ru", "ru-RU"),
    ("uk", "uk-UA"),
];

const PACK_EN: &str = include_str!("../../../../app/client/Locales/en.json");
const PACK_ZH_HANT: &str = include_str!("../../../../app/client/Locales/zh-Hant.json");
const PACK_FR: &str = include_str!("../../../../app/client/Locales/fr.json");
const PACK_ES: &str = include_str!("../../../../app/client/Locales/es.json");
const PACK_KO: &str = include_str!("../../../../app/client/Locales/ko.json");
const PACK_JA: &str = include_str!("../../../../app/client/Locales/ja.json");
const PACK_RU: &str = include_str!("../../../../app/client/Locales/ru.json");
const PACK_UK: &str = include_str!("../../../../app/client/Locales/uk.json");

fn embedded_pack_json(code: &str) -> Option<&'static str> {
    match code {
        "zh-Hant" => Some(PACK_ZH_HANT),
        "fr" => Some(PACK_FR),
        "es" => Some(PACK_ES),
        "ko" => Some(PACK_KO),
        "ja" => Some(PACK_JA),
        "ru" => Some(PACK_RU),
        "uk" => Some(PACK_UK),
        _ => None,
    }
}

fn packs() -> &'static HashMap<&'static str, HashMap<String, String>> {
    static PACKS: OnceLock<HashMap<&'static str, HashMap<String, String>>> = OnceLock::new();
    PACKS.get_or_init(|| {
        let mut map = HashMap::new();
        for code in ["zh-Hant", "fr", "es", "ko", "ja", "ru", "uk"] {
            if let Some(raw) = embedded_pack_json(code) {
                let parsed: HashMap<String, String> =
                    serde_json::from_str(raw).unwrap_or_default();
                map.insert(code, parsed);
            }
        }
        map
    })
}

fn strings_map() -> &'static HashMap<&'static str, (&'static str, &'static str)> {
    static MAP: OnceLock<HashMap<&'static str, (&'static str, &'static str)>> = OnceLock::new();
    MAP.get_or_init(|| STRINGS.iter().map(|&(k, zh, en)| (k, (zh, en))).collect())
}

fn active_code_lock() -> &'static RwLock<&'static str> {
    static ACTIVE: OnceLock<RwLock<&'static str>> = OnceLock::new();
    ACTIVE.get_or_init(|| RwLock::new(L::detect("auto", &system_ui_locale())))
}

#[cfg(windows)]
fn system_ui_locale() -> String {
    use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
    // Map common Windows UI LANGIDs and fall back to GetUserDefaultLocaleName.
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultLocaleName(lp_locale_name: *mut u16, cch_locale_name: i32) -> i32;
    }
    let lang_id = unsafe { GetUserDefaultUILanguage() };
    let primary = lang_id & 0x3FF;
    let sub = (lang_id >> 10) & 0x3F;
    if primary == 0x04 {
        return match sub {
            0x01 | 0x03 | 0x05 => "zh-Hant".to_string(),
            _ => "zh-CN".to_string(),
        };
    }
    let mut buf = [0u16; 85];
    let len = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
    if len > 1 {
        return String::from_utf16_lossy(&buf[..(len as usize - 1)]);
    }
    "en-US".to_string()
}

#[cfg(not(windows))]
fn system_ui_locale() -> String {
    std::env::var("LC_ALL")
        .or_else(|_| std::env::var("LANG"))
        .unwrap_or_else(|_| "en-US".to_string())
}

pub struct L;

impl L {
    /// Resolves `"auto"` or an explicit locale choice against a Windows/BCP-47 culture name.
    pub fn detect(choice: &str, windows_culture: &str) -> &'static str {
        if let Some(&(code, _)) = SUPPORTED_LOCALES.iter().find(|&&(c, _)| c == choice) {
            return code;
        }
        let lower = windows_culture.trim().to_ascii_lowercase();
        let parts: Vec<&str> = lower.split(['-', '_', '.']).collect();
        match parts.first().copied().unwrap_or("") {
            "zh" => {
                if parts
                    .iter()
                    .any(|p| matches!(*p, "hant" | "tw" | "hk" | "mo"))
                {
                    "zh-Hant"
                } else {
                    "zh"
                }
            }
            "fr" => "fr",
            "es" => "es",
            "ko" => "ko",
            "ja" => "ja",
            "ru" => "ru",
            "uk" => "uk",
            _ => "en",
        }
    }

    pub fn code() -> &'static str {
        *active_code_lock().read().unwrap()
    }

    pub fn use_lang(choice: &str) -> &'static str {
        let resolved = Self::detect(choice, &system_ui_locale());
        *active_code_lock().write().unwrap() = resolved;
        resolved
    }

    pub fn t(key: &str) -> String {
        Self::t_for(Self::code(), key)
    }

    pub fn t_for(code: &str, key: &str) -> String {
        if let Some(pack) = packs().get(code) {
            if let Some(val) = pack.get(key) {
                return val.clone();
            }
        }
        if let Some(&(zh, en)) = strings_map().get(key) {
            return if code == "zh" { zh } else { en }.to_string();
        }
        key.to_string()
    }

    pub fn f(key: &str, args: &[&dyn Display]) -> String {
        Self::format_template(&Self::t(key), args)
    }

    pub fn f_for(code: &str, key: &str, args: &[&dyn Display]) -> String {
        Self::format_template(&Self::t_for(code, key), args)
    }

    pub fn format_template(template: &str, args: &[&dyn Display]) -> String {
        static PH_RE: OnceLock<Regex> = OnceLock::new();
        let re = PH_RE.get_or_init(|| {
            Regex::new(r"\{(\d+)(?:,[^}:]+)?(?::([^}]+))?\}").expect("valid placeholder regex")
        });
        let mut out = String::with_capacity(template.len() + 16);
        let mut last = 0usize;
        for cap in re.captures_iter(template) {
            let m = cap.get(0).unwrap();
            out.push_str(&template[last..m.start()]);
            let idx = cap[1].parse::<usize>().ok();
            let fmt = cap.get(2).map(|g| g.as_str());
            if let Some(val) = idx.and_then(|i| args.get(i)) {
                let s = val.to_string();
                if let Some(spec) = fmt {
                    if spec.eq_ignore_ascii_case("P0") {
                        if let Ok(num) = s.parse::<f64>() {
                            out.push_str(&format!("{}%", (num * 100.0).round() as i64));
                        } else {
                            out.push_str(&s);
                        }
                    } else {
                        out.push_str(&s);
                    }
                } else {
                    out.push_str(&s);
                }
            } else {
                out.push_str(m.as_str());
            }
            last = m.end();
        }
        out.push_str(&template[last..]);
        out
    }

    /// Returns all translated strings for `code` (used by `nd://locale` IPC).
    pub fn strings_for(code: &str) -> BTreeMap<String, String> {
        let resolved = Self::detect(code, &system_ui_locale());
        let mut out = BTreeMap::new();
        for &(k, _, _) in STRINGS {
            out.insert(k.to_string(), Self::t_for(resolved, k));
        }
        out
    }

    /// Writes canonical English strings sorted by key to `path` for Crowdin (`Locales/en.json`).
    pub fn export_source(path: &Path) -> io::Result<usize> {
        let mut english = BTreeMap::new();
        for &(k, _, en) in STRINGS {
            english.insert(k, en);
        }
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent)?;
        }
        let mut text = serde_json::to_string_pretty(&english)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        text.push('\n');
        fs::write(path, text.as_bytes())?;
        Ok(english.len())
    }

    /// Validates all 9 locales, placeholder parity, and `app/client/Locales/en.json` parity.
    pub fn self_test() -> Result<(usize, usize), Vec<String>> {
        static PH_RE: OnceLock<Regex> = OnceLock::new();
        let ph_re = PH_RE.get_or_init(|| {
            Regex::new(r"\{\d+(?:,[^}:]+)?(?::[^}]+)?\}").expect("placeholder regex")
        });
        let placeholders = |text: &str| -> Vec<String> {
            let mut v: Vec<String> = ph_re
                .find_iter(text)
                .map(|m| m.as_str().to_string())
                .collect();
            v.sort();
            v
        };

        let mut failures = Vec::new();
        for (input, want) in [
            ("zh-CN", "zh"),
            ("zh-TW", "zh-Hant"),
            ("zh-Hans", "zh"),
            ("zh-HK", "zh-Hant"),
            ("zh-Hant", "zh-Hant"),
            ("zh-MO", "zh-Hant"),
            ("fr-CA", "fr"),
            ("es-MX", "es"),
            ("ko-KR", "ko"),
            ("ja-JP", "ja"),
            ("ru-RU", "ru"),
            ("ru-KZ", "ru"),
            ("uk-UA", "uk"),
            ("de-DE", "en"),
        ] {
            if Self::detect("auto", input) != want {
                failures.push(format!("incorrect auto locale for {input}"));
            }
        }

        let all_packs = packs();
        let all_strings = strings_map();
        for &code in &["zh-Hant", "fr", "es", "ko", "ja", "ru", "uk"] {
            if Self::detect(code, "de-DE") != code {
                failures.push(format!("explicit locale {code} was not applied"));
            }
            let Some(translated) = all_packs.get(code) else {
                failures.push(format!("missing embedded locale pack {code}"));
                continue;
            };
            for &(key, zh, en) in STRINGS {
                let original = if code == "zh-Hant" { zh } else { en };
                let Some(val) = translated.get(key).filter(|s| !s.trim().is_empty()) else {
                    failures.push(format!("{code}: missing {key}"));
                    continue;
                };
                if placeholders(val) != placeholders(original) {
                    failures.push(format!("{code}: incompatible placeholders in {key}"));
                }
            }
            for key in translated.keys() {
                if !all_strings.contains_key(key.as_str()) {
                    failures.push(format!("{code}: unknown key {key}"));
                }
            }
        }

        match serde_json::from_str::<HashMap<String, String>>(PACK_EN) {
            Ok(exported) => {
                if exported.len() != all_strings.len()
                    || STRINGS
                        .iter()
                        .any(|&(k, _, en)| exported.get(k).map(String::as_str) != Some(en))
                {
                    failures.push(
                        "Locales/en.json is out of date: run --export-locale-source".to_string(),
                    );
                }
            }
            Err(e) => failures.push(format!("invalid embedded en.json: {e}")),
        }

        if failures.is_empty() {
            Ok((SUPPORTED_LOCALES.len(), STRINGS.len()))
        } else {
            Err(failures)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setup_prompt_names_the_local_command_in_every_locale() {
        let path = Path::new(r"D:\Apps\猫 传送\nekodrop-mcp.exe");
        for &(code, _) in SUPPORTED_LOCALES {
            let text = L::f_for(code, "mcp.setupPrompt", &[&path.display()]);
            for token in ["`nekodrop`", "`stdio`", "`--stdio`", "`overview`"] {
                assert!(text.contains(token), "{code}: missing {token}");
            }
            assert!(text.contains(&format!("`{}`", path.display())), "{code}");
        }
    }

    #[test]
    fn l10n_self_test_and_formatting() {
        let (langs, count) = L::self_test().expect("all 9 locales valid");
        assert_eq!(langs, 9);
        assert_eq!(count, 1006);
        assert_eq!(L::t_for("zh", "set.tab.race"), "竞速");
        assert_eq!(L::t_for("ja", "set.tab.race"), "レース");
        assert_eq!(L::t_for("zh", "set.tab.mcp"), "AI 助手");
        assert_eq!(L::t_for("ja", "mcp.copy"), "コピー");
        assert_eq!(L::t_for("zh", "set.uiFont"), "界面字体");
        assert_eq!(L::t_for("zh", "about.capture"), "抓取日志");
        assert_eq!(L::t_for("en", "about.updates"), "Update settings");

        assert_eq!(L::t_for("en", "verb"), "Send with nekodrop");
        assert_eq!(L::t_for("zh", "verb"), "用 nekodrop 发送");
        assert_eq!(L::f_for("en", "send.sending", &[&0.5]), "Sending 50%");
        assert_eq!(L::f_for("zh", "done.items", &[&3]), "3 个项目");

        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("en.json");
        let written = L::export_source(&out).unwrap();
        assert_eq!(written, count);
        let parsed: BTreeMap<String, String> =
            serde_json::from_str(&fs::read_to_string(&out).unwrap()).unwrap();
        assert_eq!(parsed.len(), count);
    }
}

//! JSON-backed localization for the desktop interface.
//!
//! The catalogs in `locales/` are the source of user-facing text. Embedded
//! copies keep the binary usable from any working directory and act as the
//! trust anchor for external files. A `locales/` directory can override an
//! embedded catalog only when its bytes match the embedded SHA-256 hash and
//! its key set matches the trusted schema. English is always the initial
//! language and the fallback when a selected catalog lacks a key.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use sha2::{Digest, Sha256};

const ENGLISH_CATALOG_SHA256: &str =
    "3f66cd6f524a25fb8cd1fa096f206b5050dab6a7c7f350fb188a4cc8abf172e2";
const SWEDISH_CATALOG_SHA256: &str =
    "f94c2c62f7f30718a351e1150638edb89344a70a9292c520f108b3d544055342";

/// A language available in the game interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    /// English, the default language.
    English,
    /// Swedish.
    Swedish,
}

impl Language {
    /// All supported languages in their display order.
    pub const ALL: [Self; 2] = [Self::English, Self::Swedish];

    /// Return the language identifier stored in the JSON catalog.
    pub const fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Swedish => "sv",
        }
    }

    /// Return the JSON file name associated with this language.
    pub const fn file_name(self) -> &'static str {
        match self {
            Self::English => "en.json",
            Self::Swedish => "sv.json",
        }
    }
}

#[derive(Debug, Clone)]
struct Catalog {
    strings: BTreeMap<String, String>,
}

impl Catalog {
    fn empty() -> Self {
        Self {
            strings: BTreeMap::new(),
        }
    }

    fn parse_json(language: Language, json: &str) -> Option<Self> {
        let value: serde_json::Value = serde_json::from_str(json).ok()?;
        if value.get("language")?.as_str()? != language.code() {
            return None;
        }
        let strings = value.get("strings")?.as_object()?;
        let mut catalog = BTreeMap::new();
        for (key, value) in strings {
            catalog.insert(key.clone(), value.as_str()?.to_owned());
        }
        Some(Self { strings: catalog })
    }

    fn embedded_json(language: Language) -> &'static str {
        match language {
            Language::English => include_str!("../locales/en.json"),
            Language::Swedish => include_str!("../locales/sv.json"),
        }
    }

    fn expected_hash(language: Language) -> &'static str {
        match language {
            Language::English => ENGLISH_CATALOG_SHA256,
            Language::Swedish => SWEDISH_CATALOG_SHA256,
        }
    }

    fn parse_and_validate(language: Language, json: &str) -> Option<Self> {
        let catalog = Self::parse_json(language, json)?;
        let trusted = Self::parse_json(language, Self::embedded_json(language))?;
        if catalog.strings.len() != trusted.strings.len()
            || !catalog
                .strings
                .keys()
                .all(|key| trusted.strings.contains_key(key))
        {
            return None;
        }
        Some(catalog)
    }

    fn embedded(language: Language) -> Self {
        Self::parse_and_validate(language, Self::embedded_json(language))
            .unwrap_or_else(Self::empty)
    }

    fn from_trusted_json(language: Language, json: &str) -> Option<Self> {
        if sha256_hex(json) != Self::expected_hash(language) {
            return None;
        }
        Self::parse_and_validate(language, json)
    }
}

fn sha256_hex(json: &str) -> String {
    format!("{:x}", Sha256::digest(json.as_bytes()))
}

/// JSON-backed translations with English fallback and runtime language switching.
#[derive(Debug, Clone)]
pub struct I18n {
    english: Catalog,
    swedish: Catalog,
    language: Language,
}

impl Default for I18n {
    fn default() -> Self {
        Self {
            english: Catalog::embedded(Language::English),
            swedish: Catalog::embedded(Language::Swedish),
            language: Language::English,
        }
    }
}

impl I18n {
    /// Create an instance using the embedded catalogs and English as default.
    pub fn new() -> Self {
        Self::default()
    }

    /// Load catalogs from a directory, retaining embedded fallbacks for failures.
    ///
    /// The directory should contain `en.json` and `sv.json`. Invalid or missing
    /// files are ignored independently so one bad catalog cannot disable the game.
    pub fn from_directory(directory: &Path) -> Self {
        let mut i18n = Self::default();
        i18n.load_directory(directory);
        i18n
    }

    /// Load catalogs from the working directory or beside the executable.
    ///
    /// Embedded catalogs are used when no readable external catalog is found.
    pub fn load() -> Self {
        let mut i18n = Self::default();
        i18n.load_directory(Path::new("locales"));
        if let Ok(executable) = std::env::current_exe()
            && let Some(parent) = executable.parent()
        {
            i18n.load_directory(&parent.join("locales"));
            i18n.load_directory(&parent.join("../locales"));
        }
        i18n
    }

    /// Return the currently selected language.
    pub const fn language(&self) -> Language {
        self.language
    }

    /// Select a language for subsequent text lookups.
    pub fn set_language(&mut self, language: Language) {
        self.language = language;
    }

    /// Toggle between English and Swedish and return the new language.
    pub fn toggle_language(&mut self) -> Language {
        self.language = match self.language {
            Language::English => Language::Swedish,
            Language::Swedish => Language::English,
        };
        self.language
    }

    /// Return a localized string, falling back to English and then the key.
    pub fn text(&self, key: &str) -> String {
        self.catalog()
            .strings
            .get(key)
            .or_else(|| self.english.strings.get(key))
            .cloned()
            .unwrap_or_else(|| key.to_owned())
    }

    /// Format a localized template with named `{placeholder}` values.
    pub fn format(&self, key: &str, values: &[(&str, String)]) -> String {
        let mut rendered = self.text(key);
        for (name, value) in values {
            let placeholder = format!("{{{name}}}");
            rendered = rendered.replace(&placeholder, value);
        }
        rendered
    }

    /// Return the localized display name for a one-based campaign level.
    pub fn level_name(&self, level: u8) -> String {
        self.text(&format!("level.{level}"))
    }

    /// Return the localized name of the currently selected language.
    pub fn language_name(&self) -> String {
        self.text("language_name")
    }

    fn catalog(&self) -> &Catalog {
        match self.language {
            Language::English => &self.english,
            Language::Swedish => &self.swedish,
        }
    }

    fn load_directory(&mut self, directory: &Path) {
        for language in Language::ALL {
            if let Some(catalog) = read_catalog(directory, language) {
                match language {
                    Language::English => self.english = catalog,
                    Language::Swedish => self.swedish = catalog,
                }
            }
        }
    }
}

fn read_catalog(directory: &Path, language: Language) -> Option<Catalog> {
    let path = directory.join(language.file_name());
    let json = fs::read_to_string(path).ok()?;
    Catalog::from_trusted_json(language, &json)
}

#[cfg(test)]
mod tests {
    use super::{Catalog, I18n, Language, sha256_hex};

    #[test]
    fn embedded_catalogs_have_matching_nonempty_keys() {
        let english = Catalog::embedded(Language::English);
        let swedish = Catalog::embedded(Language::Swedish);
        assert_eq!(
            english.strings.keys().collect::<Vec<_>>(),
            swedish.strings.keys().collect::<Vec<_>>()
        );
        for (key, value) in &english.strings {
            assert!(!key.is_empty());
            assert!(!value.is_empty());
            assert!(!swedish.strings[key].is_empty());
        }
    }

    #[test]
    fn english_is_default_and_toggle_selects_swedish() {
        let mut i18n = I18n::new();
        assert_eq!(i18n.language(), Language::English);
        assert_eq!(i18n.text("score"), "SCORE");
        assert_eq!(i18n.toggle_language(), Language::Swedish);
        assert_eq!(i18n.text("score"), "POÄNG");
        assert_eq!(i18n.toggle_language(), Language::English);
        assert_eq!(i18n.text("score"), "SCORE");
    }

    #[test]
    fn templates_replace_named_values() {
        let i18n = I18n::new();
        let rendered = i18n.format(
            "unlocked",
            &[("current", "03".to_owned()), ("total", "10".to_owned())],
        );
        assert_eq!(rendered, "UNLOCKED 03 / 10");
    }

    #[test]
    fn invalid_or_mismatched_json_is_rejected() {
        assert!(Catalog::parse_json(Language::English, "not json").is_none());
        assert!(
            Catalog::parse_json(
                Language::English,
                r#"{"language":"sv","strings":{"score":"POÄNG"}}"#
            )
            .is_none()
        );
    }

    #[test]
    fn missing_selected_key_falls_back_to_english() {
        let mut i18n = I18n::new();
        i18n.set_language(Language::Swedish);
        i18n.swedish.strings.remove("score");
        assert_eq!(i18n.text("score"), "SCORE");
    }

    #[test]
    fn trusted_hashes_match_the_embedded_catalogs() {
        assert_eq!(
            sha256_hex(Catalog::embedded_json(Language::English)),
            Catalog::expected_hash(Language::English)
        );
        assert_eq!(
            sha256_hex(Catalog::embedded_json(Language::Swedish)),
            Catalog::expected_hash(Language::Swedish)
        );
        assert!(
            Catalog::from_trusted_json(
                Language::English,
                Catalog::embedded_json(Language::English)
            )
            .is_some()
        );
    }

    #[test]
    fn tampered_or_incomplete_external_catalogs_are_rejected() {
        let tampered = Catalog::embedded_json(Language::English).replace("SCORE", "TAMPERED");
        assert!(Catalog::from_trusted_json(Language::English, &tampered).is_none());
        assert!(
            Catalog::parse_and_validate(Language::English, r#"{"language":"en","strings":{}}"#)
                .is_none()
        );
    }
}

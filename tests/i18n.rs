//! Integration tests for the public JSON localization API.

use std::path::Path;

use tetris3d::{I18n, Language};

#[test]
fn public_api_defaults_to_english_and_switches_to_swedish() {
    let mut i18n = I18n::new();
    assert_eq!(i18n.language(), Language::English);
    assert_eq!(i18n.text("score"), "SCORE");
    assert_eq!(i18n.level_name(1), "MIDNIGHT ARCADE");

    i18n.set_language(Language::Swedish);
    assert_eq!(i18n.text("score"), "POÄNG");
    assert_eq!(i18n.level_name(1), "MIDNATTENS ARKAD");
    assert_eq!(i18n.language_name(), "SVENSKA");
}

#[test]
fn both_catalogs_cover_all_ten_levels() {
    let mut i18n = I18n::new();
    for language in Language::ALL {
        i18n.set_language(language);
        for level in 1..=10 {
            let name = i18n.level_name(level);
            assert!(!name.is_empty());
            assert!(!name.starts_with("level."));
        }
    }
}

#[test]
fn external_json_directory_is_loaded() {
    let directory = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/locales"));
    let mut i18n = I18n::from_directory(directory);
    assert_eq!(i18n.text("score"), "SCORE");
    i18n.set_language(Language::Swedish);
    assert_eq!(i18n.text("score"), "POÄNG");
}

use shared_model::ParsedConfig;
use shared::test_support::TempDir;
use shared_model::Language;
use source_files::parse_config;
use std::fs;

#[test]
fn missing_malformed_and_non_object_settings_use_defaults() {
    let dir = TempDir::new("invalid");
    let path = dir.join("ccting.json");
    assert_eq!(parse_config(&path), ParsedConfig::default());
    for text in ["{bad", "42", "[]", r#"{"include":["a"],}"#] {
        fs::write(&path, text).unwrap();
        assert_eq!(parse_config(&path), ParsedConfig::default());
    }
}

#[test]
fn overrides_use_normalized_keys_and_keep_the_last_valid_language() {
    let dir = TempDir::new("extensions");
    let path = dir.join("ccting.json");
    fs::write(
        &path,
        r#"{"extensions":{" FOO ":"lua",".foo":"rust","foo":"bogus","a.b":"rust","bad/path":"lua","bar":5}}"#,
    )
    .unwrap();
    assert_eq!(
        parse_config(&path).scan.overrides,
        [(".foo".into(), Language::Rust)].into()
    );
}

#[test]
fn pattern_lists_trim_strings_and_drop_invalid_entries_in_order() {
    let dir = TempDir::new("patterns");
    let path = dir.join("ccting.json");
    fs::write(&path,r#"{"include":[" a/ ",2,"","b/","a/"],"exclude":[false," x/ "],"includeIgnored":[" repo/ "],"deprioritize":[" vendor/ "]}"#).unwrap();
    let parsed = parse_config(&path);
    assert_eq!(parsed.scan.include, ["a/", "b/", "a/"]);
    assert_eq!(parsed.scan.exclude, ["x/"]);
    assert_eq!(parsed.scan.include_ignored, ["repo/"]);
    assert_eq!(parsed.deprioritize, ["vendor/"]);
}

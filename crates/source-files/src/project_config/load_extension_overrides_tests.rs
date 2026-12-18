// codechi:test zit
//! `load_extension_overrides`: the `extensions` map, validated and normalized (the fork's `extractExtensions`,
//! `normalizeExtKey` and the JavaScript `trim`).

use std::fs;

use super::project_config_test_support::{config_path, language_map, write_config, TempRoot};
use crate::load_extension_overrides;
use ::shared::Language;

/// Every language the fork's `isLanguageSupported` accepts: 32 with a tree-sitter grammar, 9 with a custom extractor.
const SUPPORTED: [&str; 41] = [
    "typescript", "tsx", "javascript", "jsx", "python", "go", "rust", "java", "c", "cpp", "csharp", "php", "ruby",
    "swift", "kotlin", "dart", "pascal", "scala", "lua", "r", "luau", "objc", "cfml", "cfscript", "cfquery", "cobol",
    "vbnet", "erlang", "solidity", "terraform", "arkts", "nix", "svelte", "vue", "astro", "liquid", "razor", "yaml",
    "twig", "xml", "properties",
];

#[test]
#[ignore = "real temp dir"]
fn a_missing_config_is_empty() {
    let dir = TempRoot::new("ext-missing");
    assert!(load_extension_overrides(&dir.path).is_empty());
}

#[test]
#[ignore = "real temp dir"]
fn a_missing_root_folder_is_empty() {
    let dir = TempRoot::new("ext-no-root");
    assert!(load_extension_overrides(&dir.path.join("not-there")).is_empty());
}

#[test]
#[ignore = "real temp dir"]
fn a_folder_at_the_config_path_is_empty() {
    let dir = TempRoot::new("ext-dir-at-file");
    fs::create_dir(config_path(&dir.path)).unwrap();
    assert!(load_extension_overrides(&dir.path).is_empty());
}

#[test]
#[ignore = "real temp dir"]
fn malformed_json_is_empty() {
    let dir = TempRoot::new("ext-malformed");
    write_config(&dir.path, r#"{ "extensions": { ".foo": "typescript" "#);
    assert!(load_extension_overrides(&dir.path).is_empty());
}

#[test]
#[ignore = "real temp dir"]
fn a_non_object_root_is_empty() {
    for text in ["null", "42", "\"text\"", "true", r#"[".foo"]"#] {
        let dir = TempRoot::new("ext-root");
        write_config(&dir.path, text);
        assert!(load_extension_overrides(&dir.path).is_empty(), "{text}");
    }
}

#[test]
#[ignore = "real temp dir"]
fn a_non_object_extensions_value_is_empty() {
    for text in [
        r#"{"extensions": "nope"}"#,
        r#"{"extensions": [".foo"]}"#,
        r#"{"extensions": null}"#,
        r#"{"extensions": 7}"#,
        r#"{"extensions": {}}"#,
    ] {
        let dir = TempRoot::new("ext-field");
        write_config(&dir.path, text);
        assert!(load_extension_overrides(&dir.path).is_empty(), "{text}");
    }
}

#[test]
#[ignore = "real temp dir"]
fn keys_are_trimmed_given_a_dot_and_lowercased() {
    let dir = TempRoot::new("ext-normalize");
    write_config(
        &dir.path,
        r#"{"extensions": {"  Foo  ": "lua", "BAR": "go", ".Baz": "rust", "ÀB": "python"}}"#,
    );
    assert_eq!(
        load_extension_overrides(&dir.path),
        language_map(&[
            (".foo", Language::Lua),
            (".bar", Language::Go),
            (".baz", Language::Rust),
            (".àb", Language::Python),
        ])
    );
}

#[test]
#[ignore = "real temp dir"]
fn a_byte_order_mark_is_trimmed_from_a_key_but_a_next_line_is_not() {
    let dir = TempRoot::new("ext-js-trim");
    write_config(&dir.path, r#"{"extensions": {"﻿foo": "typescript", "\u0085bar": "go"}}"#);
    assert_eq!(
        load_extension_overrides(&dir.path),
        language_map(&[(".foo", Language::Typescript), (".\u{0085}bar", Language::Go)])
    );
}

#[test]
#[ignore = "real temp dir"]
fn colliding_keys_keep_the_entry_written_last() {
    let first = TempRoot::new("ext-collide-a");
    write_config(&first.path, r#"{"extensions": {"foo": "lua", ".FOO": "go"}}"#);
    assert_eq!(load_extension_overrides(&first.path), language_map(&[(".foo", Language::Go)]));

    let second = TempRoot::new("ext-collide-b");
    write_config(&second.path, r#"{"extensions": {".FOO": "go", " foo ": "lua"}}"#);
    assert_eq!(load_extension_overrides(&second.path), language_map(&[(".foo", Language::Lua)]));
}

#[test]
#[ignore = "real temp dir"]
fn blank_dot_multi_part_and_path_keys_are_skipped() {
    let dir = TempRoot::new("ext-bad-keys");
    write_config(
        &dir.path,
        r#"{"extensions": {"": "lua", "   ": "lua", "﻿": "lua", ".": "lua", "..": "lua", ".d.ts": "typescript", "a.b": "go", "a/b": "go", "/b": "go", "a\\b": "go", "foo/": "go", ".ok": "rust"}}"#,
    );
    assert_eq!(load_extension_overrides(&dir.path), language_map(&[(".ok", Language::Rust)]));
}

#[test]
#[ignore = "real temp dir"]
fn raw_non_string_values_are_skipped() {
    let dir = TempRoot::new("ext-raw-values");
    write_config(
        &dir.path,
        r#"{"extensions": {".num": 42, ".nul": null, ".arr": ["typescript"], ".bool": true, ".obj": {"a": "typescript"}, ".ok": "typescript"}}"#,
    );
    assert_eq!(load_extension_overrides(&dir.path), language_map(&[(".ok", Language::Typescript)]));
}

#[test]
#[ignore = "real temp dir"]
fn unknown_mis_cased_padded_and_blank_languages_are_skipped() {
    let dir = TempRoot::new("ext-bad-values");
    write_config(
        &dir.path,
        r#"{"extensions": {".u": "unknown", ".t": "TypeScript", ".p": "PYTHON", ".pad": " typescript ", ".typo": "pyhton", ".empty": "", ".ok": "python"}}"#,
    );
    assert_eq!(load_extension_overrides(&dir.path), language_map(&[(".ok", Language::Python)]));
}

#[test]
#[ignore = "real temp dir"]
fn every_one_of_the_forty_one_supported_languages_is_accepted() {
    let dir = TempRoot::new("ext-supported");
    let extensions: serde_json::Map<String, serde_json::Value> =
        SUPPORTED.iter().map(|name| (format!(".ext-{name}"), (*name).into())).collect();
    write_config(&dir.path, &serde_json::json!({ "extensions": extensions }).to_string());
    let loaded = load_extension_overrides(&dir.path);
    assert_eq!(loaded.len(), SUPPORTED.len());
    for name in SUPPORTED {
        assert_eq!(loaded.get(&format!(".ext-{name}")).copied().map(Language::as_str), Some(name), "{name}");
    }
}

#[test]
#[ignore = "real temp dir"]
fn a_deeply_nested_invalid_extension_value_is_skipped_and_the_others_load() {
    let dir = TempRoot::new("ext-deep-invalid");
    let deep = format!("{}{}{}", "[".repeat(512), r#""go""#, "]".repeat(512));
    write_config(&dir.path, &format!(r#"{{"extensions": {{".deep": {deep}, ".ok": "rust"}}}}"#));
    assert_eq!(load_extension_overrides(&dir.path), language_map(&[(".ok", Language::Rust)]));
}

// Collisions are settled in JavaScript's enumeration order: canonical array-index keys (0 to 4294967294) first in
// ascending order, then every other key in insertion order.
#[test]
#[ignore = "real temp dir"]
fn a_numeric_key_is_enumerated_first_so_the_dotted_key_wins_a_collision() {
    let dir = TempRoot::new("ext-numeric-first");
    write_config(&dir.path, r#"{"extensions": {".1": "lua", "1": "go"}}"#);
    assert_eq!(load_extension_overrides(&dir.path), language_map(&[(".1", Language::Lua)]));
}

// Canonical array-index keys precede ordinary keys regardless of their source positions.
#[test]
#[ignore = "real temp dir"]
fn the_source_order_of_a_numeric_key_does_not_change_the_winner() {
    let dir = TempRoot::new("ext-numeric-reversed");
    write_config(&dir.path, r#"{"extensions": {"1": "go", ".1": "lua"}}"#);
    assert_eq!(load_extension_overrides(&dir.path), language_map(&[(".1", Language::Lua)]));
}

#[test]
#[ignore = "real temp dir"]
fn the_canonical_index_4294967294_is_enumerated_first() {
    let dir = TempRoot::new("ext-index-max");
    write_config(&dir.path, r#"{"extensions": {".4294967294": "lua", "4294967294": "go"}}"#);
    assert_eq!(load_extension_overrides(&dir.path), language_map(&[(".4294967294", Language::Lua)]));
}

// Preservation guard: 4294967295 is not an array index, so it keeps source order (the later key wins).
#[test]
#[ignore = "real temp dir"]
fn the_key_4294967295_is_an_ordinary_key_that_keeps_source_order() {
    let dir = TempRoot::new("ext-index-past-max");
    write_config(&dir.path, r#"{"extensions": {".4294967295": "lua", "4294967295": "go"}}"#);
    assert_eq!(load_extension_overrides(&dir.path), language_map(&[(".4294967295", Language::Go)]));
}

// Preservation guard: "01" is not canonical, so it keeps source order (the later key wins).
#[test]
#[ignore = "real temp dir"]
fn a_leading_zero_key_is_an_ordinary_key_that_keeps_source_order() {
    let dir = TempRoot::new("ext-leading-zero");
    write_config(&dir.path, r#"{"extensions": {".01": "lua", "01": "go"}}"#);
    assert_eq!(load_extension_overrides(&dir.path), language_map(&[(".01", Language::Go)]));
}

#[test]
#[ignore = "real temp dir"]
fn a_reassigned_numeric_key_is_still_enumerated_first() {
    let dir = TempRoot::new("ext-numeric-reassigned");
    write_config(&dir.path, r#"{"extensions": {".1": "lua", "1": "go", "1": "rust"}}"#);
    assert_eq!(load_extension_overrides(&dir.path), language_map(&[(".1", Language::Lua)]));
}

// Preservation guard: a reassigned key keeps its first position, so the later ".FOO" entry still wins.
#[test]
#[ignore = "real temp dir"]
fn a_reassigned_ordinary_key_keeps_its_original_position() {
    let dir = TempRoot::new("ext-reassigned-ordinary");
    write_config(&dir.path, r#"{"extensions": {".foo": "lua", ".FOO": "go", ".foo": "rust"}}"#);
    assert_eq!(load_extension_overrides(&dir.path), language_map(&[(".foo", Language::Go)]));
}

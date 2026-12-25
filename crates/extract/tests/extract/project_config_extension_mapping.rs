// codechi:test rit
//! Custom extension to language mapping (the fork's `extension-mapping.test.ts`): `ccting.json` `extensions` as the
//! detection choke points see it (`detect_language`, `is_source_file`), its loader's validation, and the extract-side
//! path from a mapped file to its extracted nodes. Zero config keeps the built-in behaviour.

use std::time::{Duration, SystemTime};

use serde_json::json;
use ::source_files::detect_language;
use ::extract::extract_file;
use ::source_files::is_source_file;
use ::source_files::load_extension_overrides;
use ::source_files::load_scan_config;
use ::source_files::test_support::{config_path, set_mtime, write_config};
use ::shared::Language;

use crate::discovery_support::{scan, temp_tree, write};
use crate::project_config_support::{has, language_map, write_json};

const WIDGET: &str = "export function widgetHandler(x: number): number { return x + 1; }\n";

#[test]
fn detection_maps_a_custom_extension_only_when_the_overrides_name_it() {
    let overrides = language_map(&[(".foo", Language::Typescript)]);
    assert_eq!(detect_language("a/b.foo", None, None, None), Language::Unknown);
    assert!(!is_source_file("a/b.foo", None, None));

    assert_eq!(detect_language("a/b.foo", None, Some(&overrides), None), Language::Typescript);
    assert!(is_source_file("a/b.foo", Some(&overrides), None));
}

#[test]
fn a_user_mapping_takes_precedence_over_a_built_in_extension() {
    let overrides = language_map(&[(".h", Language::Cpp)]);
    assert_eq!(detect_language("x.h", None, None, None), Language::C);
    assert_eq!(detect_language("x.h", None, Some(&overrides), None), Language::Cpp);
}

#[test]
fn zero_config_detection_is_unchanged() {
    assert_eq!(detect_language("x.ts", None, None, None), Language::Typescript);
    assert_eq!(detect_language("x.py", None, None, None), Language::Python);
    assert!(is_source_file("x.ts", None, None));
    assert!(!is_source_file("x.unknownext", None, None));
}

#[test]
fn the_extension_loader_is_empty_without_a_config() {
    let dir = temp_tree("ext-loader-empty");
    assert!(load_extension_overrides(&dir.root).is_empty());
}

#[test]
fn the_extension_loader_loads_and_validates_a_well_formed_map() {
    let dir = temp_tree("ext-loader-valid");
    write_json(&dir.root, &json!({"extensions": {".foo": "typescript", ".bar": "python"}}));
    assert_eq!(
        load_extension_overrides(&dir.root),
        language_map(&[(".foo", Language::Typescript), (".bar", Language::Python)])
    );
}

#[test]
fn the_extension_loader_normalizes_keys_by_adding_a_dot_and_lowercasing() {
    let dir = temp_tree("ext-loader-normalize");
    write_json(&dir.root, &json!({"extensions": {"foo": "lua", ".BAR": "go"}}));
    assert_eq!(load_extension_overrides(&dir.root), language_map(&[(".foo", Language::Lua), (".bar", Language::Go)]));
}

#[test]
fn the_extension_loader_skips_entries_whose_target_is_not_a_supported_language() {
    let dir = temp_tree("ext-loader-targets");
    write_json(&dir.root, &json!({"extensions": {".foo": "typescript", ".bad": "pyhton", ".x": "unknown"}}));
    assert_eq!(load_extension_overrides(&dir.root), language_map(&[(".foo", Language::Typescript)]));
}

#[test]
fn the_extension_loader_skips_multi_part_and_otherwise_unusable_keys() {
    let dir = temp_tree("ext-loader-keys");
    write_json(
        &dir.root,
        &json!({"extensions": {".d.ts": "typescript", "a/b": "go", ".": "lua", ".ok": "rust"}}),
    );
    assert_eq!(load_extension_overrides(&dir.root), language_map(&[(".ok", Language::Rust)]));
}

#[test]
fn the_extension_loader_ignores_malformed_json() {
    let dir = temp_tree("ext-loader-malformed");
    write_config(&dir.root, "{ not: valid json ");
    assert!(load_extension_overrides(&dir.root).is_empty());
}

#[test]
fn the_extension_loader_ignores_a_non_object_extensions_field() {
    let dir = temp_tree("ext-loader-nonobject");
    write_json(&dir.root, &json!({"extensions": "nope"}));
    assert!(load_extension_overrides(&dir.root).is_empty());
}

#[test]
fn the_extension_loader_picks_up_a_changed_config() {
    let dir = temp_tree("ext-loader-changed");
    write_json(&dir.root, &json!({"extensions": {".foo": "typescript"}}));
    assert_eq!(load_extension_overrides(&dir.root), language_map(&[(".foo", Language::Typescript)]));

    write_json(&dir.root, &json!({"extensions": {".foo": "go"}}));
    set_mtime(&config_path(&dir.root), SystemTime::now() + Duration::from_secs(2));
    assert_eq!(load_extension_overrides(&dir.root), language_map(&[(".foo", Language::Go)]));
}

#[test]
fn a_mapped_custom_extension_is_scanned_detected_and_extracted() {
    let dir = temp_tree("ext-e2e-on");
    let root = dir.root.as_path();
    write_json(root, &json!({"extensions": {".foo": "typescript"}}));
    write(root, "widget.foo", WIDGET);

    let config = load_scan_config(root);
    assert!(has(&scan(root, &config), "widget.foo"));
    let language = detect_language("widget.foo", None, Some(&config.overrides), Some(root));
    assert_eq!(language, Language::Typescript);
    let extracted = extract_file("widget.foo", WIDGET, language).expect("the kernel extracts a typescript file");
    assert!(extracted
        .nodes
        .iter()
        .any(|node| node.name == "widgetHandler" && node.language == Language::Typescript));
}

#[test]
fn without_the_config_the_same_file_is_neither_scanned_nor_detected() {
    let dir = temp_tree("ext-e2e-off");
    let root = dir.root.as_path();
    write(root, "widget.foo", WIDGET);

    let config = load_scan_config(root);
    assert!(!has(&scan(root, &config), "widget.foo"));
    assert_eq!(detect_language("widget.foo", None, None, Some(root)), Language::Unknown);
    assert!(!is_source_file("widget.foo", None, Some(root)));
}

// codechi:test zit
//! `add_include_ignored_patterns`: the explicit opt-in writer (the fork's `addIncludeIgnoredPatterns`). It merges
//! into `includeIgnored`, keeps everything else, refuses malformed JSON, writes pretty JSON, and invalidates the cache.
//! Every test here takes the cache lock, because each write clears the process-wide cache.

use std::fs;
use std::path::Path;

use serde_json::{json, Value};

use super::project_config_test_support::{cache_lock, config_path, mtime, set_mtime, strings, write_config, TempRoot};
use crate::add_include_ignored_patterns;
use crate::load_exclude_patterns;
use crate::load_include_ignored_patterns;

/// The writer's result for one new pattern, as its error kind on failure.
fn add_one(root: &Path, pattern: &str) -> Result<usize, std::io::ErrorKind> {
    add_include_ignored_patterns(root, &strings(&[pattern])).map_err(|err| err.kind())
}

/// The byte offset of each key in `raw`, or `usize::MAX` when it is absent.
fn offsets(raw: &str, keys: &[&str]) -> Vec<usize> {
    keys.iter().map(|key| raw.find(*key).unwrap_or(usize::MAX)).collect()
}

fn read_text(root: &Path) -> String {
    fs::read_to_string(config_path(root)).unwrap()
}

fn read_value(root: &Path) -> Value {
    serde_json::from_str(&read_text(root)).unwrap()
}

#[test]
#[ignore = "real temp dir"]
fn a_missing_config_is_created_with_the_patterns() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-create");
    assert_eq!(add_include_ignored_patterns(&dir.path, &strings(&["mtc-a/", "mtc-b/"])).unwrap(), 2);
    assert_eq!(read_value(&dir.path), json!({ "includeIgnored": ["mtc-a/", "mtc-b/"] }));
}

#[test]
#[ignore = "real temp dir"]
fn unrelated_keys_and_nested_values_are_kept() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-keep");
    write_config(
        &dir.path,
        r#"{"extensions": {".foo": "typescript"}, "exclude": ["static/"], "nested": {"a": [1, {"b": null}]}, "includeIgnored": ["x/"]}"#,
    );
    assert_eq!(add_include_ignored_patterns(&dir.path, &strings(&["y/"])).unwrap(), 1);
    assert_eq!(
        read_value(&dir.path),
        json!({
            "extensions": {".foo": "typescript"},
            "exclude": ["static/"],
            "nested": {"a": [1, {"b": null}]},
            "includeIgnored": ["x/", "y/"],
        })
    );
}

#[test]
#[ignore = "real temp dir"]
fn existing_entries_are_kept_in_place() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-verbatim");
    write_config(&dir.path, r#"{"includeIgnored": ["a/", "", "  b/  ", "a/", 42, null, "c/"]}"#);
    assert_eq!(add_include_ignored_patterns(&dir.path, &strings(&["d/"])).unwrap(), 1);
    assert_eq!(read_value(&dir.path)["includeIgnored"], json!(["a/", "", "  b/  ", "a/", 42, null, "c/", "d/"]));
}

#[test]
#[ignore = "real temp dir"]
fn new_patterns_are_deduplicated_exactly_and_not_trimmed() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-dedupe");
    write_config(&dir.path, r#"{"includeIgnored": ["a/"]}"#);
    let added = add_include_ignored_patterns(&dir.path, &strings(&["a/", " a/", "a/", "b/", "b/"])).unwrap();
    assert_eq!(added, 2);
    assert_eq!(read_value(&dir.path)["includeIgnored"], json!(["a/", " a/", "b/"]));
}

#[test]
#[ignore = "real temp dir"]
fn a_blank_new_pattern_is_written_as_given() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-blank");
    assert_eq!(add_include_ignored_patterns(&dir.path, &strings(&[""])).unwrap(), 1);
    assert_eq!(read_value(&dir.path)["includeIgnored"], json!([""]));
}

#[test]
#[ignore = "real temp dir"]
fn a_non_array_include_ignored_is_refused_and_left_intact() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-non-array");
    let text = r#"{"includeIgnored": "oops"}"#;
    write_config(&dir.path, text);
    let err = add_include_ignored_patterns(&dir.path, &strings(&["mtc-a/"])).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
    assert_eq!(err.to_string(), "ccting.json includeIgnored is not an array — fix it by hand, then re-run.");
    assert_eq!(fs::read(config_path(&dir.path)).unwrap(), text.as_bytes());
}

#[test]
#[ignore = "real temp dir"]
fn a_valid_non_object_root_is_refused_and_left_intact() {
    let _guard = cache_lock();
    for text in ["[1, 2]", "\"text\"", "null", "42"] {
        let dir = TempRoot::new("add-root");
        write_config(&dir.path, text);
        let err = add_include_ignored_patterns(&dir.path, &strings(&["a/"])).expect_err(text);
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidData, "{text}");
        assert_eq!(err.to_string(), "ccting.json is not a JSON object — fix it by hand, then re-run.", "{text}");
        assert_eq!(fs::read(config_path(&dir.path)).unwrap(), text.as_bytes(), "{text}");
    }
}

#[test]
#[ignore = "real temp dir"]
fn malformed_json_is_refused_with_the_message_and_the_bytes_intact() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-malformed");
    let bad = "{ not: valid json ";
    write_config(&dir.path, bad);
    let err = add_include_ignored_patterns(&dir.path, &strings(&["mtc-a/"])).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
    assert_eq!(err.to_string(), "ccting.json is not valid JSON — fix it by hand, then re-run.");
    assert_eq!(read_text(&dir.path), bad);
}

#[test]
#[ignore = "real temp dir"]
fn an_empty_config_file_is_refused_and_left_empty() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-empty");
    write_config(&dir.path, "");
    assert!(add_include_ignored_patterns(&dir.path, &strings(&["mtc-a/"])).is_err());
    assert_eq!(read_text(&dir.path), "");
}

#[test]
#[ignore = "real temp dir"]
fn a_folder_at_the_config_path_is_an_error() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-dir-at-file");
    fs::create_dir(config_path(&dir.path)).unwrap();
    assert!(add_include_ignored_patterns(&dir.path, &strings(&["mtc-a/"])).is_err());
    assert!(config_path(&dir.path).is_dir());
}

#[cfg(unix)]
#[test]
#[ignore = "real temp dir"]
fn a_fifo_at_the_config_path_is_refused_and_left_intact() {
    use std::os::unix::fs::FileTypeExt;

    let _guard = cache_lock();
    let dir = TempRoot::new("add-fifo-at-file");
    crate::file_access::make_fifo(&config_path(&dir.path));
    let err = add_include_ignored_patterns(&dir.path, &strings(&["b/"])).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
    assert!(fs::symlink_metadata(config_path(&dir.path)).unwrap().file_type().is_fifo());
}

#[test]
#[ignore = "real temp dir"]
fn the_file_is_written_as_pretty_json_with_a_trailing_newline() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-pretty");
    add_include_ignored_patterns(&dir.path, &strings(&["mtc-a/"])).unwrap();
    let raw = read_text(&dir.path);
    assert!(raw.ends_with('\n'));
    assert!(raw.contains("\n  \"includeIgnored\""), "{raw}");
}

#[test]
#[ignore = "real temp dir"]
fn zero_additions_still_rewrite_the_file() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-zero");
    write_config(&dir.path, r#"{"includeIgnored":["a/"]}"#);
    assert_eq!(add_include_ignored_patterns(&dir.path, &strings(&["a/"])).unwrap(), 0);
    let raw = read_text(&dir.path);
    assert!(raw.ends_with('\n'));
    assert!(raw.contains("\n  \"includeIgnored\""), "{raw}");
}

#[test]
#[ignore = "real temp dir"]
fn a_write_invalidates_the_cache_even_when_the_mtime_is_unchanged() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-cache");
    write_config(&dir.path, r#"{"includeIgnored": ["a/"]}"#);
    let pinned = mtime(&config_path(&dir.path));
    assert_eq!(load_include_ignored_patterns(&dir.path), strings(&["a/"]));
    add_include_ignored_patterns(&dir.path, &strings(&["b/"])).unwrap();
    set_mtime(&config_path(&dir.path), pinned);
    assert_eq!(load_include_ignored_patterns(&dir.path), strings(&["a/", "b/"]));
}

#[test]
#[ignore = "real temp dir"]
fn a_successful_write_clears_other_roots_but_a_failed_write_does_not() {
    let _guard = cache_lock();
    let first = TempRoot::new("add-all-roots");
    let second = TempRoot::new("add-failed-root");
    write_config(&first.path, r#"{"includeIgnored":["old/"]}"#);
    let pinned = mtime(&config_path(&first.path));
    assert_eq!(load_include_ignored_patterns(&first.path), strings(&["old/"]));
    write_config(&first.path, r#"{"includeIgnored":["new/"]}"#);
    set_mtime(&config_path(&first.path), pinned);
    write_config(&second.path, "bad");
    assert!(add_include_ignored_patterns(&second.path, &strings(&["x/"])).is_err());
    assert_eq!(load_include_ignored_patterns(&first.path), strings(&["old/"]));
    fs::remove_file(config_path(&second.path)).unwrap();
    fs::create_dir(config_path(&second.path)).unwrap();
    assert!(add_include_ignored_patterns(&second.path, &strings(&["x/"])).is_err());
    assert_eq!(load_include_ignored_patterns(&first.path), strings(&["old/"]));
    fs::remove_dir(config_path(&second.path)).unwrap();
    add_include_ignored_patterns(&second.path, &strings(&["x/"])).unwrap();
    assert_eq!(load_include_ignored_patterns(&first.path), strings(&["new/"]));
}

#[test]
#[ignore = "real temp dir and threads"]
fn concurrent_writers_merge_without_losing_each_others_patterns() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-concurrent");
    let barrier = std::sync::Barrier::new(3);
    std::thread::scope(|scope| {
        let writers: Vec<_> = ["a/", "b/"].into_iter().map(|pattern| {
            let barrier = &barrier;
            let root = &dir.path;
            scope.spawn(move || {
                barrier.wait();
                add_include_ignored_patterns(root, &strings(&[pattern])).unwrap()
            })
        }).collect();
        barrier.wait();
        for writer in writers {
            assert_eq!(writer.join().unwrap(), 1);
        }
    });
    let mut patterns = load_include_ignored_patterns(&dir.path);
    patterns.sort();
    assert_eq!(patterns, strings(&["a/", "b/"]));
}

#[test]
#[ignore = "real temp dir"]
fn writer_uses_nodes_replacement_decoding_for_invalid_utf8() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-utf8");
    fs::write(config_path(&dir.path), b"{\"other\":\"\xff\"}").unwrap();
    add_include_ignored_patterns(&dir.path, &strings(&["a/"])).unwrap();
    assert_eq!(read_value(&dir.path), json!({"other":"\u{fffd}", "includeIgnored":["a/"]}));
}

#[test]
#[ignore = "real temp dir"]
fn a_lone_surrogate_escape_in_an_unrelated_value_is_kept_as_written() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-surrogate");
    write_config(&dir.path, r#"{"exclude": ["static/"], "unrelated": "\ud800"}"#);
    assert_eq!(add_one(&dir.path,"y/"), Ok(1));
    assert!(read_text(&dir.path).contains(r"\ud800"), "{}", read_text(&dir.path));
    assert_eq!(load_include_ignored_patterns(&dir.path), strings(&["y/"]));
    assert_eq!(load_exclude_patterns(&dir.path), strings(&["static/"]));
}

#[test]
#[ignore = "real temp dir"]
fn a_deeply_nested_unrelated_value_is_accepted_and_kept() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-deep");
    let deep = format!("{}{}", "[".repeat(512), "]".repeat(512));
    write_config(&dir.path, &format!(r#"{{"exclude": ["static/"], "unrelated": {deep}}}"#));
    assert_eq!(add_one(&dir.path,"y/"), Ok(1));
    assert_eq!(load_include_ignored_patterns(&dir.path), strings(&["y/"]));
    assert_eq!(load_exclude_patterns(&dir.path), strings(&["static/"]));
}

#[test]
#[ignore = "real temp dir"]
fn an_integer_past_2_to_the_53_is_written_as_the_nearest_double() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-big-int");
    write_config(&dir.path, r#"{"unrelated": 9007199254740993}"#);
    assert_eq!(add_one(&dir.path,"y/"), Ok(1));
    assert_eq!(read_value(&dir.path)["unrelated"], json!(9007199254740992u64));
}

#[test]
#[ignore = "real temp dir"]
fn negative_zero_is_written_as_zero() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-negative-zero");
    write_config(&dir.path, r#"{"unrelated": -0.0}"#);
    assert_eq!(add_one(&dir.path,"y/"), Ok(1));
    assert_eq!(read_value(&dir.path)["unrelated"], json!(0));
}

#[test]
#[ignore = "real temp dir"]
fn a_number_overflowing_to_infinity_is_written_as_null() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-overflow");
    write_config(&dir.path, r#"{"unrelated": 1e400}"#);
    assert_eq!(add_one(&dir.path,"y/"), Ok(1));
    assert_eq!(read_value(&dir.path)["unrelated"], json!(null));
}

#[test]
#[ignore = "real temp dir"]
fn an_integer_valued_float_is_written_as_an_integer() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-float-integer");
    write_config(&dir.path, r#"{"unrelated": 1.0}"#);
    assert_eq!(add_one(&dir.path,"y/"), Ok(1));
    assert_eq!(read_value(&dir.path)["unrelated"], json!(1));
}

#[test]
#[ignore = "real temp dir"]
fn exponent_notation_follows_the_javascript_thresholds() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-exponent");
    write_config(&dir.path, r#"{"small": 1e-7, "threshold": 0.000001}"#);
    assert_eq!(add_one(&dir.path,"y/"), Ok(1));
    let raw = read_text(&dir.path);
    assert!(raw.contains("\"small\": 1e-7"), "{raw}");
    assert!(raw.contains("\"threshold\": 0.000001"), "{raw}");
}

#[test]
#[ignore = "real temp dir"]
fn canonical_index_keys_are_written_first_in_ascending_order() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-index-order");
    write_config(&dir.path, r#"{"zeta": 1, "10": 2, "2": 3, "0": 4}"#);
    assert_eq!(add_one(&dir.path,"y/"), Ok(1));
    let raw = read_text(&dir.path);
    let order = offsets(&raw, &["\"0\":", "\"2\":", "\"10\":", "\"zeta\":", "\"includeIgnored\":"]);
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{raw}");
}

#[test]
#[ignore = "real temp dir"]
fn only_canonical_uint32_indices_move_and_other_keys_keep_their_place() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-index-boundary");
    write_config(&dir.path, r#"{"zeta": 1, "4294967295": 2, "01": 3, "4294967294": 4}"#);
    assert_eq!(add_one(&dir.path,"y/"), Ok(1));
    let raw = read_text(&dir.path);
    let order = offsets(&raw, &["\"4294967294\":", "\"zeta\":", "\"4294967295\":", "\"01\":", "\"includeIgnored\":"]);
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{raw}");
}

#[test]
#[ignore = "real temp dir"]
fn a_duplicate_key_keeps_its_first_position_with_its_last_value() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-duplicate-key");
    write_config(&dir.path, r#"{"zeta": 1, "alpha": 2, "zeta": 3}"#);
    assert_eq!(add_one(&dir.path,"y/"), Ok(1));
    let raw = read_text(&dir.path);
    let order = offsets(&raw, &["\"zeta\":", "\"alpha\":", "\"includeIgnored\":"]);
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{raw}");
    assert_eq!(read_value(&dir.path)["zeta"], json!(3));
}

#[test]
#[ignore = "real temp dir"]
fn json_with_a_comment_or_trailing_comma_is_refused_and_left_intact() {
    let _guard = cache_lock();
    for bad in [r#"{"includeIgnored": ["a/"], /* note */}"#, r#"{"includeIgnored": ["a/"],}"#] {
        let dir = TempRoot::new("add-invalid-json");
        write_config(&dir.path, bad);
        assert_eq!(add_one(&dir.path,"y/"), Err(std::io::ErrorKind::InvalidData), "{bad}");
        assert_eq!(read_text(&dir.path), bad);
    }
}

#[test]
#[ignore = "real temp dir"]
fn writer_preserves_utf16_keys_and_existing_patterns_without_lossy_deduplication() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-utf16");
    write_config(&dir.path, r#"{"\ud800":"\udc00","includeIgnored":["\ud800","�","\ud800"],"pair":"😀"}"#);
    assert_eq!(add_include_ignored_patterns(&dir.path, &strings(&["�", "x/"])).unwrap(), 1);
    let raw = read_text(&dir.path);
    assert!(raw.contains(r#""\ud800": "\udc00""#), "{raw}");
    assert_eq!(raw.matches(r#""\ud800""#).count(), 3, "{raw}");
    assert!(raw.contains("\"pair\": \"😀\""), "{raw}");
    assert_eq!(load_include_ignored_patterns(&dir.path), strings(&["�", "�", "�", "x/"]));
}

#[test]
#[ignore = "real temp dir"]
fn replacement_includeignored_uses_the_last_value_and_first_property_position() {
    let _guard = cache_lock();
    let dir = TempRoot::new("add-last-array");
    write_config(&dir.path, r#"{"before":0,"includeIgnored":["old/"],"after":1,"includeIgnored":["new/"]}"#);
    assert_eq!(add_one(&dir.path, "x/"), Ok(1));
    let raw = read_text(&dir.path);
    assert_eq!(raw.matches("\"includeIgnored\":").count(), 1);
    let order = offsets(&raw, &["\"before\":", "\"includeIgnored\":", "\"after\":"]);
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{raw}");
    assert_eq!(read_value(&dir.path)["includeIgnored"], json!(["new/", "x/"]));
}

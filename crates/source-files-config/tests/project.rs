use serde_json::{json, Value};
use shared::test_support::TempDir;
use source_files_config::*;
use source_files_validation::PROJECT_CONFIG_FILENAME;
use std::fs;

#[test]
fn opt_in_preserves_other_fields_and_only_appends_new_patterns() {
    let dir = TempDir::new("opt-in");
    let path = dir.join(PROJECT_CONFIG_FILENAME);
    fs::write(&path, r#"{"includeIgnored":["a/",1,"a/"],"other":{"x":[1,true]}}"#).unwrap();
    assert_eq!(add_include_ignored_patterns(&dir.path, &["a/".into(), " b/ ".into(), " b/ ".into()]).unwrap(), 1);
    let written: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(written, json!({"includeIgnored":["a/","a/"," b/ "],"other":{"x":[1,true]}}));
}

#[test]
fn invalid_json_is_left_intact() {
    let dir = TempDir::new("malformed");
    let path = dir.join(PROJECT_CONFIG_FILENAME);
    fs::write(&path, "{bad").unwrap();
    let err = add_include_ignored_patterns(&dir.path, &["new".into()]).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
    assert_eq!(fs::read_to_string(path).unwrap(), "{bad");
}

#[test]
fn an_opt_in_refreshes_a_cached_scan_even_at_the_same_mtime() {
    let dir = TempDir::new("opt-in-cache");
    let path = dir.join(PROJECT_CONFIG_FILENAME);
    fs::write(&path, r#"{"includeIgnored":["a/"],"include":["src"],"exclude":["gen"],"extensions":{"extra":"rust"}}"#)
        .unwrap();
    let before = fs::metadata(&path).unwrap().modified().unwrap();
    let scan = load_scan_config(&dir.path);
    assert_eq!(scan.include, ["src"]);
    assert_eq!(scan.exclude, ["gen"]);
    assert_eq!(scan.overrides[".extra"], shared::Language::Rust);
    assert_eq!(scan.include_ignored, ["a/"]);
    add_include_ignored_patterns(&dir.path, &["b/".into()]).unwrap();
    fs::File::options().write(true).open(path).unwrap().set_modified(before).unwrap();
    assert_eq!(load_scan_config(&dir.path).include_ignored, ["a/", "b/"]);
}

#[test]
fn concurrent_writers_merge_without_losing_each_others_patterns() {
    let dir = TempDir::new("add-concurrent");
    let barrier = std::sync::Barrier::new(3);
    std::thread::scope(|scope| {
        let writers = ["a/", "b/"].map(|pattern| {
            let barrier = &barrier;
            let root = &dir.path;
            scope.spawn(move || {
                barrier.wait();
                add_include_ignored_patterns(root, &[pattern.into()]).unwrap()
            })
        });
        barrier.wait();
        for writer in writers {
            assert_eq!(writer.join().unwrap(), 1);
        }
    });
    let mut patterns = load_include_ignored_patterns(&dir.path);
    patterns.sort();
    assert_eq!(patterns, ["a/", "b/"]);
}

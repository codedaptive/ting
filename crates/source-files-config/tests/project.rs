use serde_json::{json, Value};
use shared::test_support::TempDir;
use source_data::PROJECT_CONFIG_FILENAME;
use source_files_config::*;
use std::fs;

#[test]
fn opt_in_preserves_other_fields_and_only_appends_new_patterns() {
    let dir = TempDir::new("opt-in");
    let path = dir.join(PROJECT_CONFIG_FILENAME);
    fs::write(&path, r#"{"includeIgnored":["a/",1,"a/"],"other":{"x":[1,true]}}"#).unwrap();
    assert_eq!(
        add_include_ignored_patterns(&dir.path, &["a/".into(), " b/ ".into(), " b/ ".into()]).unwrap(),
        1
    );
    let written: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        written,
        json!({"includeIgnored":["a/","a/"," b/ "],"other":{"x":[1,true]}})
    );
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
    fs::write(
        &path,
        r#"{"includeIgnored":["a/"],"include":["src"],"exclude":["gen"],"extensions":{"extra":"rust"}}"#,
    )
    .unwrap();
    let before = fs::metadata(&path).unwrap().modified().unwrap();
    let scan = load_scan_config(&dir.path);
    assert_eq!(scan.include, ["src"]);
    assert_eq!(scan.exclude, ["gen"]);
    assert_eq!(scan.overrides[".extra"], shared::Language::Rust);
    assert_eq!(scan.include_ignored, ["a/"]);
    add_include_ignored_patterns(&dir.path, &["b/".into()]).unwrap();
    fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(before)
        .unwrap();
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

#[test]
fn loaders_share_a_snapshot_and_clear_on_request() {
    let dir = TempDir::new("fields");
    let file = dir.join(PROJECT_CONFIG_FILENAME);
    for input in [
        None,
        Some("{"),
        Some("{}"),
        Some(r#"{"include":[1],"extensions":false}"#),
    ] {
        if let Some(text) = input {
            fs::write(&file, text).unwrap();
            clear_project_config_cache();
        }
        assert!(load_extension_overrides(&dir.path).is_empty());
        assert!(load_include_patterns(&dir.path).is_empty());
        assert!(load_exclude_patterns(&dir.path).is_empty());
        assert!(load_include_ignored_patterns(&dir.path).is_empty());
        assert!(load_deprioritize_patterns(&dir.path).is_empty());
        assert!(load_scan_config(&dir.path).include.is_empty());
    }
    let mtime = fs::metadata(&file).unwrap().modified().unwrap();
    fs::write(
        &file,
        r#"{"include":[" a "],"exclude":["b"],"includeIgnored":["c"],"deprioritize":["d"],"extensions":{"X":"rust"}}"#,
    )
    .unwrap();
    fs::File::options()
        .write(true)
        .open(&file)
        .unwrap()
        .set_modified(mtime)
        .unwrap();
    clear_project_config_cache();
    assert_eq!(load_include_patterns(&dir.path), ["a"]);
    assert_eq!(load_exclude_patterns(&dir.path), ["b"]);
    assert_eq!(load_include_ignored_patterns(&dir.path), ["c"]);
    assert_eq!(load_deprioritize_patterns(&dir.path), ["d"]);
    assert_eq!(load_extension_overrides(&dir.path)[".x"], shared::Language::Rust);
    fs::remove_file(&file).unwrap();
    assert!(load_scan_config(&dir.path).overrides.is_empty());
    assert_eq!(
        add_include_ignored_patterns(&dir.join("missing"), &[])
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::NotFound
    );
}

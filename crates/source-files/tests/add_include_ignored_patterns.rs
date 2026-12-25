// codechi:test zit
use std::fs;

use source_files::{add_include_ignored_patterns, PROJECT_CONFIG_FILENAME};

#[allow(unused)]
#[path = "../src/test_support/mod.rs"]
mod test_support;
#[cfg(unix)]
use test_support::make_fifo;
use test_support::{cache_lock, config_path, strings, write_config, TempRoot};

#[test]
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
fn a_valid_non_object_root_is_refused_and_left_intact() {
    let _guard = cache_lock();
    for text in ["[1, 2]", "[]", "\"text\"", "null", "42"] {
        let dir = TempRoot::new("add-root");
        write_config(&dir.path, text);
        let err = add_include_ignored_patterns(&dir.path, &strings(&["a/"])).expect_err(text);
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidData, "{text}");
        assert_eq!(err.to_string(), "ccting.json is not a JSON object — fix it by hand, then re-run.", "{text}");
        assert_eq!(fs::read(config_path(&dir.path)).unwrap(), text.as_bytes(), "{text}");
    }
}

#[cfg(unix)]
#[test]
fn a_fifo_at_the_config_path_is_refused_and_left_intact() {
    use std::os::unix::fs::FileTypeExt;

    let _guard = cache_lock();
    let dir = TempRoot::new("add-fifo-at-file");
    make_fifo(&config_path(&dir.path));
    let err = add_include_ignored_patterns(&dir.path, &strings(&["b/"])).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
    assert!(fs::symlink_metadata(config_path(&dir.path)).unwrap().file_type().is_fifo());
}

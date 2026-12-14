//! Shared checks for any source tree. Each check asks its caller to supply a fresh tree.

use shared_model::Language;
use crate::{SourceLanguage, SourceRead, SourceSettings};
use source_data::MAX_SOURCE_FILE_SIZE_BYTES;
use std::io::ErrorKind;
use std::path::Path;

/// Check reads on a tree containing empty, binary, at-limit and over-limit files.
pub fn reads<S: SourceRead + ?Sized>(source: &S, root: &Path) {
    for (name, expected) in read_files() {
        let path = root.join(name);
        let real = source.path_within_root(root, name).unwrap();
        assert_eq!(source.path_within_root(root, &format!("tmp/../{name}")), Some(real.clone()));
        assert_eq!(source.path_within_root(root, path.to_str().unwrap()), Some(real.clone()));
        assert_eq!(source.read_unbounded_source(&real).unwrap(), expected);
        let stat = source.stat(&path).unwrap();
        assert_eq!(stat.size, expected.len() as u64);
        let read = source.read_bounded_source(&path).unwrap();
        assert_eq!(read.stat, stat);
        assert_eq!(
            read.bytes,
            (stat.size <= MAX_SOURCE_FILE_SIZE_BYTES).then_some(expected)
        );
    }
    assert!(source.exists(root));
    assert!(source.exists(&root.join("empty")));
    assert!(!source.exists(&root.join("missing")));
    assert!(!source.entry_missing(root));
    assert!(!source.entry_missing(&root.join("empty")));
    assert!(source.entry_missing(&root.join("missing")));
    assert!(source.entry_missing(&root.join("empty/child")));
    assert!(!source.entry_missing(&root.join("bad\0path")));
    assert_eq!(source.path_within_root(root, ".."), None);
    assert_eq!(source.path_within_root(root, "missing"), None);
    for (path, error) in [
        (root.to_owned(), ErrorKind::InvalidInput),
        (root.join("missing"), ErrorKind::NotFound),
    ] {
        assert_eq!(source.read_unbounded_source(&path).unwrap_err().kind(), error);
        assert_eq!(source.stat(&path).unwrap_err().kind(), error);
        assert_eq!(source.read_bounded_source(&path).unwrap_err().kind(), error);
    }
}

/// Supply the exact bytes used to check both sides of the size limit.
pub fn read_files() -> [(&'static str, Vec<u8>); 4] {
    let limit = MAX_SOURCE_FILE_SIZE_BYTES as usize;
    [
        ("empty", vec![]),
        ("binary", vec![0, 255, 1]),
        ("limit", vec![42; limit]),
        ("large", vec![7; limit + 1]),
    ]
}

/// Settings and project files shared by both implementations.
pub const PROJECT: &[(&str, &[u8])] = &[
    (
        "ccting.json",
        br#"{"include":[" keep/ "," also/ "],"exclude":[" skip/ ",5," extra/ "],"includeIgnored":["sub/"," repo/ "],
        "extensions":{" EXTRA ":"rust","bad":"bogus"},"deprioritize":[" low/ ",false]}"#,
    ),
    (".gitignore", b"hidden/\nkeep/\n"),
    ("hidden/no.rs", b""),
    ("hidden/pkg/.gitignore", b"private.rs\n"),
    ("keep/yes.rs", b""),
    ("src/main.rs", b"fn main() {}"),
    ("src/tool.EXTRA", b""),
    ("skip/no.rs", b""),
    ("node_modules/no.js", b""),
    (".ccting/no.rs", b""),
    ("notes.txt", b""),
    ("theme/templates/card.json", b"{}"),
    ("theme/layout/theme.liquid", b""),
    ("templates/plain.json", b"{}"),
    ("broken/ccting.json", b"{"),
    ("other/ccting.json", b"[]"),
    (
        "preserve/ccting.json",
        br#"{"x":"\ud800","includeIgnored":["a/",false,"a/"]}"#,
    ),
];

/// Check that invalid fields are skipped independently and each root has its own settings.
pub fn settings<S: SourceSettings + ?Sized>(source: &S, root: &Path, folder: &str) {
    let scan = source.load_scan_config(root);
    assert_eq!(scan.index_folder, folder);
    assert_eq!(scan.include, ["keep/", "also/"]);
    assert_eq!(scan.exclude, ["skip/", "extra/"]);
    assert_eq!(scan.include_ignored, ["sub/", "repo/"]);
    assert_eq!(scan.overrides, [(".extra".into(), Language::Rust)].into());
    assert_eq!(source.load_deprioritize_patterns(root), ["low/"]);
    for dir in ["broken", "other", "src", "missing"] {
        let path = root.join(dir);
        let config = source.load_scan_config(&path);
        assert!(config.include.is_empty() && config.exclude.is_empty() && config.include_ignored.is_empty());
        assert!(config.overrides.is_empty());
        assert_eq!(config.index_folder, scan.index_folder);
        assert!(source.load_deprioritize_patterns(&path).is_empty());
    }
}

/// Check marker lookup and fallback to ordinary detection, including content and overrides.
pub fn languages<S: SourceLanguage + ?Sized>(source: &S, root: &Path) {
    for (name, accepted) in [
        ("theme/templates/card.json", true),
        ("templates/plain.json", false),
        ("src/main.rs", true),
        ("x.EXTRA", false),
    ] {
        assert_eq!(source.is_source_file(root, name, None), accepted, "{name}");
    }
    let detect = |name| source.detect_language(root, name, None, None);
    assert_eq!(detect("theme/templates/card.json"), Language::Liquid);
    assert_eq!(detect("templates/plain.json"), Language::Unknown);
    assert_eq!(detect("src/main.rs"), Language::Rust);
    assert_eq!(
        source.detect_language(root, "x.js", Some("// @flow"), None),
        Language::Tsx
    );
    let map = [(".extra".into(), Language::Go)].into();
    assert!(source.is_source_file(root, "x.EXTRA", Some(&map)));
    assert_eq!(source.detect_language(root, "x.EXTRA", None, Some(&map)), Language::Go);
}

mod discovery;
pub use discovery::{discovery, scope};

mod project;
pub use project::{edit_settings, ignores, repositories, suggestion_limit, REPOS};

mod trees;
pub use trees::{git_tree, links, rules, GIT_TREE, LINKS, RULES, TRACKED};

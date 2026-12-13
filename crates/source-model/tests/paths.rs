use source_data::ScanSkipStats;
use source_model::*;
use std::path::Path;

#[test]
fn forms() {
    assert_eq!(normalize_path("a\\b/c"), "a/b/c");
    assert_eq!(normalize_path(""), "");
    assert_eq!(lexical_path("a//b/.././c").as_deref(), Some("a/c"));
    assert_eq!(lexical_path("a/..").as_deref(), Some(""));
    assert_eq!(lexical_path("a/../../c"), None);
    let root = Path::new("root");
    assert_eq!(relative_path(root, Path::new("root/a/b")).as_deref(), Some("a/b"));
    assert_eq!(relative_path(root, root), None);
    assert_eq!(relative_path(root, Path::new("other")), None);
    assert_eq!(include_ignored_pattern_for("a*[?]/"), "/a\\*\\[?]/");
    assert_eq!(include_ignored_pattern_for(""), "/");
}

#[test]
fn skip_folders() {
    for name in [".ccting", ".codegraph", ".ccting-wsl", ".codegraph-dev", ".idx"] {
        assert!(is_index_folder(name, ".idx"));
        assert!(has_git_or_index_part(&format!("src/{name}/a"), ".idx"));
    }
    for bad in ["", ".", "..", "a/b", "a\\b"] {
        assert!(!is_index_folder(bad, bad));
        assert_eq!(index_folder_from(Some(bad.as_ref())), ".ccting");
    }
    assert_eq!(index_folder_from(None), ".ccting");
    assert_eq!(index_folder_from(Some("idx".as_ref())), "idx");
    assert!(has_git_or_index_part("a/.git", "idx"));
    assert!(!has_git_or_index_part(".github/.cctingx", "idx"));
}

#[test]
fn include_roots() {
    assert!(include_static_roots(&[]).is_empty());
    assert_eq!(
        include_static_roots(&["/a/b/".into(), "a/**".into(), "src/x.rs".into(), "src/".into()]),
        ["a/", "src/"]
    );
    assert_eq!(include_static_roots(&["a/".into(), "**/foo".into()]), [""]);
}

#[test]
fn ignored_and_unrecognized() {
    assert!(optional_rules(&[]).is_none());
    assert!(optional_rules(&["a/".into()]).unwrap().ignores("A/x"));
    assert_eq!(ignore_lines(b"a\r\nb\n"), ["a", "b"]);
    for bad in [&b"a\0b"[..], &[0xff], &[]] {
        assert!(ignore_lines(bad).is_empty());
    }
    let defaults = defaults_only_ignore();
    assert!(defaults.ignores("vendor/a.rs"));
    assert!(defaults.ignores("src/build/a.js"));
    assert!(!defaults.ignores("src/build/a.rs"));
    let project = DefaultIgnore::from_patterns(&["!vendor/".into(), "!src/build/".into(), "extra/".into()]);
    assert!(project.ignores("extra/a.rs"));
    assert!(!project.ignores("vendor/a.rs"));
    assert!(!project.ignores("src/build/a.js"));
    let mut stats = ScanSkipStats::default();
    for path in ["README", ".env", "..", "a.ZIG", "b.txt", "c.txt"] {
        tally_skip(Some(&mut stats), path);
    }
    tally_skip(None, "a.x");
    assert_eq!(
        stats.unsupported_by_extension,
        [(".zig".into(), 1), (".txt".into(), 2)].into()
    );
    assert_eq!((stats.passed_over_code, stats.passed_over_data), (1, 2));
}

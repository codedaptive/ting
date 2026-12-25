// codechi:test zit
use std::fs;
use std::path::Path;

use shared::test_repo::{git, TempDir};
#[cfg(unix)]
use shared::test_support::make_fifo;
use source_files::{
    build_default_ignore_with, scan_directory_with_options, would_index, DiskFileSource, IndexAnswer, ScanConfig,
    ScanSkipStats,
};
use IndexAnswer::{Ignored, Indexed};

#[path = "../src/test_support/names_rule_file.rs"]
mod names_rule_file;
use names_rule_file::NamesRuleFile;

#[cfg(unix)]
#[path = "../src/test_support/call_with_fifo_bound.rs"]
mod call_with_fifo_bound;
#[cfg(unix)]
use call_with_fifo_bound::call_with_fifo_bound;

fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

fn check(label: &str, root: &Path, rows: &[(&str, IndexAnswer)]) {
    let config = ScanConfig::default();
    let scanned = scan_directory_with_options(root, &config, None, None);
    for (path, expected) in rows {
        assert_eq!(scanned.iter().any(|entry| entry == path), *expected == Indexed, "{label}: {path} in {scanned:?}");
        assert_eq!(would_index(root, Path::new(path), &config), *expected, "{label}: {path}");
    }
}

#[test]
fn walk_root_reads_only_the_root_cctingignore() {
    let rows: [(&str, &[(&str, &str)], &[(&str, IndexAnswer)]); 3] = [
        (
            "root rules",
            &[
                ("src/keep.ts", "x"),
                ("generated/a.ts", "x"),
                ("src/a.gen.ts", "x"),
                (".cctingignore", "generated/\n*.gen.ts\n"),
            ],
            &[("src/keep.ts", Indexed), ("generated/a.ts", Ignored), ("src/a.gen.ts", Ignored)],
        ),
        (
            "a negation re-includes a default",
            &[("node_modules/x.ts", "x"), (".cctingignore", "!node_modules/\n")],
            &[("node_modules/x.ts", Indexed)],
        ),
        ("a nested .cctingignore", &[("sub/a.ts", "x"), ("sub/.cctingignore", "a.ts\n")], &[("sub/a.ts", Indexed)]),
    ];
    for (label, files, expected) in rows {
        let tree = TempDir::new("cctingignore-walk");
        for (rel, body) in files {
            write(&tree.path, rel, body);
        }
        check(label, &tree.path, expected);
    }
}

#[test]
fn git_root_reads_only_the_root_cctingignore_even_for_tracked_files() {
    let tree = TempDir::new("cctingignore-git");
    let root = &tree.path;
    for rel in ["src/keep.ts", "generated/a.ts", "src/a.gen.ts", "sub/a.ts"] {
        write(root, rel, "x");
    }
    write(root, ".cctingignore", "generated/\n*.gen.ts\n");
    write(root, "sub/.cctingignore", "a.ts\n");
    git(root, &["init", "-q"]);
    git(root, &["add", "src/keep.ts", "generated/a.ts"]);
    git(root, &["commit", "-qm", "tracked files"]);
    check("git root", root, &[
        ("src/keep.ts", Indexed),
        ("generated/a.ts", Ignored),
        ("src/a.gen.ts", Ignored),
        ("sub/a.ts", Indexed),
    ]);
}

#[test]
fn git_root_embedded_repo_reads_its_own_cctingignore() {
    let tree = TempDir::new("cctingignore-embedded");
    let root = &tree.path;
    git(root, &["init", "-q"]);
    write(root, "embedded/src/real.ts", "x");
    write(root, "embedded/src/generated.ts", "x");
    write(root, "embedded/.cctingignore", "src/generated.ts\n");
    git(&root.join("embedded"), &["init", "-q"]);
    check("embedded repo", root, &[("embedded/src/generated.ts", Ignored), ("embedded/src/real.ts", Indexed)]);
}

#[test]
fn what_cctingignore_drops_is_counted_as_ignored() {
    for name in ["walk", "git"] {
        let tree = TempDir::new("cctingignore-tally");
        let root = &tree.path;
        for rel in ["generated/a.ts", "generated/b.ts", "src/a.gen.ts", "src/keep.ts"] {
            write(root, rel, "x");
        }
        write(root, ".cctingignore", "generated/\n*.gen.ts\n");
        if name == "git" {
            git(root, &["init", "-q"]);
            git(root, &["add", "generated/a.ts", "src/keep.ts"]);
            git(root, &["commit", "-qm", "tracked files"]);
        }
        let mut stats = ScanSkipStats::default();
        scan_directory_with_options(root, &ScanConfig::default(), None, Some(&mut stats));
        assert_eq!(stats.ignored_paths, 2, "{name}: ignored paths");
        assert_eq!(stats.ignored_data, 2, "{name}: ignored data");
    }
}

#[cfg(unix)]
#[test]
fn a_fifo_at_cctingignore_gives_no_rules_and_the_scan_returns() {
    let tree = TempDir::new("cctingignore-fifo");
    let fifo = tree.path.join(".cctingignore");
    make_fifo(&fifo);
    write(&tree.path, "keep.rs", "fn keep() {}\n");
    let root = tree.path.clone();
    call_with_fifo_bound(&fifo, move || check("fifo", &root, &[("keep.rs", Indexed)]));
}

#[test]
fn build_default_ignore_with_asks_the_vcs_it_is_given() {
    let base = std::env::temp_dir().join(format!("tessera-default-ignore-with-{}", std::process::id()));
    fs::create_dir_all(&base).unwrap();
    fs::write(base.join("rules"), "built/\n").unwrap();
    let ig = build_default_ignore_with(&NamesRuleFile(base.join("rules")), &DiskFileSource, &base.join("absent"));
    fs::remove_dir_all(&base).unwrap();
    for (path, ignored) in [("built/x.ts", true), ("src/a.ts", false)] {
        assert_eq!(ig.ignores(path), ignored, "{path}");
    }
}

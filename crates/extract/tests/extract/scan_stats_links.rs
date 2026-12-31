// codechi:test rit
//! Symbolic links on both enumeration paths. The walk follows target metadata to distinguish files from folders,
//! skips links it cannot stat, and visits each real folder once. Source detection and extension tallies use the link
//! path, not the target's name. Git lists a link under its own name without requiring a stat of the target, so a
//! dangling `.move` link is tallied on the git path but skipped by the walk.

#![cfg(unix)]

use std::os::unix::fs::symlink;
use std::path::Path;

use ::source_files::ScanConfig;

use crate::scan_stats_support::{assert_progress_matches, scan_both_built, sorted, tally, write_files};

fn make_link(root: &Path, link: &str, target: &str) {
    symlink(target, root.join(link)).unwrap();
}

#[test]
fn a_linked_regular_file_is_tallied_under_its_link_name() {
    let (git, plain) = scan_both_built(
        "link-tally",
        |root| {
            write_files(root, &[("real.move", "x")]);
            make_link(root, "link.pl", "real.move");
        },
        &ScanConfig::default(),
    );
    for run in [git, plain] {
        assert!(run.files.is_empty());
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".move", 1), (".pl", 1)]));
    }
}

#[test]
fn a_linked_source_file_is_accepted_under_its_link_name() {
    let (git, plain) = scan_both_built(
        "link-source",
        |root| {
            write_files(root, &[("real/app.ts", "export const a = 1;")]);
            make_link(root, "app-link.ts", "real/app.ts");
        },
        &ScanConfig::default(),
    );
    for run in [git, plain] {
        assert_eq!(sorted(&run.files), ["app-link.ts", "real/app.ts"]);
        assert!(run.stats.unsupported_by_extension.is_empty());
        assert_progress_matches(&run);
    }
}

#[test]
fn a_dangling_link_is_skipped_by_the_walk_and_counted_by_git() {
    let (git, plain) = scan_both_built(
        "link-dangling",
        |root| make_link(root, "dangling.move", "missing.move"),
        &ScanConfig::default(),
    );
    assert!(git.files.is_empty());
    assert_eq!(git.stats.unsupported_by_extension, tally(&[(".move", 1)]));
    assert!(plain.files.is_empty());
    assert!(plain.stats.unsupported_by_extension.is_empty());
}

#[test]
fn a_symlink_cycle_ends_and_each_unsupported_file_is_counted_once() {
    let (git, plain) = scan_both_built(
        "link-cycle",
        |root| {
            write_files(root, &[("top.move", "x"), ("sub/x.move", "x")]);
            make_link(root, "sub/up", "..");
        },
        &ScanConfig::default(),
    );
    for run in [git, plain] {
        assert!(run.files.is_empty());
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".move", 2)]));
    }
}

#[test]
fn a_linked_folder_is_walked_once_so_its_files_are_counted_once() {
    let (git, plain) = scan_both_built(
        "link-folder",
        |root| {
            write_files(root, &[("real/x.move", "x")]);
            make_link(root, "alias", "real");
        },
        &ScanConfig::default(),
    );
    for run in [git, plain] {
        assert!(run.files.is_empty());
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".move", 1)]));
    }
}

// codechi:test rit
//! The fork's scan-statistics tests at pin f2b04c92, ported to `scan_directory_with_options`: the #1502 block of
//! `__tests__/extraction.test.ts` (the git path, the walk, and the silent case) and the #1910 case of
//! `__tests__/mpeg-ts-not-typescript.test.ts`. The fork's `git commit` is `git add -A` here: the listing reads the
//! index either way. The gamma source bodies are stand-ins; what is pinned is the NUL byte in one accepted `.ts`.

use ::source_files::ScanConfig;

use crate::scan_stats_support::{
    assert_progress_matches, git_init, git_tree, plain_tree, scan, sorted, tally, tree, write_bytes, write_files,
};

const SOURCES: [(&str, &str); 3] = [
    ("app.ts", "export function greet(n: string) { return `hi ${n}`; }\n"),
    ("gamma.ts", "export const gamma = 1;\n"),
    ("gamma-nul.ts", "export const nul = 2;\0\n"),
];

/// `packets` MPEG transport-stream packets: 188 bytes each, every one opening on the 0x47 sync byte.
fn mpeg_ts(packets: usize) -> Vec<u8> {
    let mut bytes = vec![0u8; 188 * packets];
    for packet in bytes.chunks_exact_mut(188) {
        packet[0] = 0x47;
    }
    bytes
}

#[test]
fn counts_unsupported_files_by_extension_on_the_git_path_and_returns_no_sources() {
    let files = [("a.move", "module a {}"), ("b.move", "module b {}"), ("c.pl", "print 1;")];
    let t = git_tree("upstream-git", &files, true);
    let run = scan(&t.root, &ScanConfig::default());
    assert!(run.files.is_empty());
    assert_eq!(run.stats.unsupported_by_extension, tally(&[(".move", 2), (".pl", 1)]));
    assert!(run.events.is_empty());
}

#[test]
fn counts_them_on_the_filesystem_walk_too_in_a_non_git_project() {
    let t = plain_tree("upstream-walk", &[("a.move", "module a {}"), ("b.pl", "print 1;")]);
    let run = scan(&t.root, &ScanConfig::default());
    assert!(run.files.is_empty());
    assert_eq!(run.stats.unsupported_by_extension, tally(&[(".move", 1), (".pl", 1)]));
}

#[test]
fn stays_silent_when_every_file_was_indexable() {
    let t = plain_tree("upstream-silent", &[("a.ts", "export const a = 1;")]);
    let run = scan(&t.root, &ScanConfig::default());
    assert_eq!(run.files, ["a.ts"]);
    assert!(run.stats.unsupported_by_extension.is_empty());
    assert_progress_matches(&run);
}

#[test]
fn an_mpeg_clip_named_ts_is_accepted_at_discovery_and_never_tallied_on_the_walk() {
    let t = plain_tree("mpeg-walk", &SOURCES);
    write_bytes(&t.root, "testdata/clip.ts", &mpeg_ts(40));
    let run = scan(&t.root, &ScanConfig::default());
    assert_eq!(sorted(&run.files), ["app.ts", "gamma-nul.ts", "gamma.ts", "testdata/clip.ts"]);
    assert!(run.stats.unsupported_by_extension.is_empty());
}

#[test]
fn the_same_mpeg_clip_is_accepted_and_never_tallied_on_the_git_path() {
    let t = tree("mpeg-git");
    write_files(&t.root, &SOURCES);
    write_bytes(&t.root, "testdata/clip.ts", &mpeg_ts(40));
    git_init(&t.root, true);
    let run = scan(&t.root, &ScanConfig::default());
    assert_eq!(sorted(&run.files), ["app.ts", "gamma-nul.ts", "gamma.ts", "testdata/clip.ts"]);
    assert!(run.stats.unsupported_by_extension.is_empty());
}

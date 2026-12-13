use crate::done::vcs::{judge_git_calls, GitCall, Site, SiteKind};
use crate::done::Assertion;

fn call(chain: &[&str], args: &[&str]) -> GitCall {
    GitCall { chain: chain.iter().map(|s| s.to_string()).collect(), args: args.iter().map(|s| s.to_string()).collect() }
}

fn assertion(id: &str, pass: bool, evidence: &str, owner: &str, site: &str) -> Assertion {
    Assertion { id: id.into(), pass, evidence: evidence.into(), owner: owner.into(), site: site.into() }
}

fn site(path: &str, line: usize, kind: SiteKind) -> Site {
    Site { path: path.into(), line, text: "Command::new(\"git\")".into(), kind }
}

/// Sites that are not crates/vcs production spawns: a crates/vcs test file's spawn, a crates/vcs `.git` site and
/// another crate's spawn.
fn distractors() -> Vec<Site> {
    vec![
        site("crates/vcs/src/spawn_git_tests.rs", 3, SiteKind::Spawn),
        site("crates/vcs/src/x.rs", 4, SiteKind::DotGit),
        site("crates/repo-state/src/y.rs", 9, SiteKind::Spawn),
    ]
}

/// The kernel present: one crates/vcs production spawn among the distractors.
fn kernel() -> Vec<Site> {
    let mut sites = distractors();
    sites.insert(1, site("crates/vcs/src/spawn_git.rs", 7, SiteKind::Spawn));
    sites
}

const SHIM: &str = "crates/tessera-parity/tests/parity/bin/done-9.sh:1";
const BY_DESIGN: &str =
    "ccvcslib calls by subcommand (by design: ccvcslib spawns git, at v0.6.8, the tag Cargo.toml's ccvcslib line pins): ";
const CALLERS: &str =
    "callers are judged by 9a alone: a crate's own git spawn with a ccvcslib subcommand reads as ccvcslib here";
const SPAWNS: &str = "crates/vcs git spawns in the source: crates/vcs/src/spawn_git.rs:7";
const NO_SPAWNS: &str = "crates/vcs git spawns in the source: none, so no call is traced to crates/vcs";
const UNATTRIBUTED: &str = "unattributed: not a ccvcslib read, a write or a scanned crates/vcs call";
const CALLER_SITES: &str = "crates/vcs/Cargo.toml:8, crates/server-host/Cargo.toml:10";

fn zut_judge_git_calls() {
    let mut two_spawns = kernel();
    two_spawns.push(site("crates/vcs/src/other.rs", 12, SiteKind::Spawn));
    for (case, sites, calls, want) in [
        ("no ccting call: the shim saw nothing", kernel(), vec![call(&["sh", "zsh"], &["fetch"]), call(&["ccting-x"], &["init"])],
            vec![
                assertion("9b1", false, "0 git calls from ccting seen by the shim", "parity", SHIM),
                assertion("9b2", true, &format!("{BY_DESIGN}none; {CALLERS}; {SPAWNS}"), "", ""),
            ]),
        ("only ccvcslib calls, counted by subcommand", kernel(),
            vec![
                call(&["ccting", "launchd"], &["status", "-z"]),
                call(&["sh", "ccting"], &["-c", "a=b", "rev-parse", "HEAD"]),
                call(&["ccting"], &["status"]),
                call(&["ccting"], &["worktree", "list", "--porcelain"]),
                call(&["sh", "zsh"], &["fetch"]),
            ],
            vec![
                assertion("9b1", true, "4 git calls from ccting seen by the shim", "parity", SHIM),
                assertion("9b2", true, &format!("{BY_DESIGN}rev-parse 1, status 2, worktree 1; {CALLERS}; {SPAWNS}"), "", ""),
            ]),
        ("a crates/vcs call and an unattributed one fail", kernel(),
            vec![
                call(&["ccting"], &["--literal-pathspecs", "ls-files", "--", "a.rs"]),
                call(&["ccting"], &["diff"]),
                call(&["ccting"], &["blame", "a.rs"]),
            ],
            vec![
                assertion("9b1", true, "3 git calls from ccting seen by the shim", "parity", SHIM),
                assertion("9b2", false, &format!("{BY_DESIGN}diff 1; {CALLERS}; {SPAWNS}; 2 calls outside ccvcslib: git \
                    --literal-pathspecs ls-files -- a.rs (crates/vcs); git blame a.rs ({UNATTRIBUTED})"),
                    "sync, unknown", "crates/vcs/src/spawn_git.rs:7"),
            ]),
        ("an unattributed call alone", kernel(),
            vec![call(&["ccting"], &["blame", "a.rs"])],
            vec![
                assertion("9b1", true, "1 git calls from ccting seen by the shim", "parity", SHIM),
                assertion("9b2", false, &format!("{BY_DESIGN}none; {CALLERS}; {SPAWNS}; 1 calls outside ccvcslib: git \
                    blame a.rs ({UNATTRIBUTED})"), "unknown", "unknown"),
            ]),
        ("writes fail at ccvcslib's callers", kernel(),
            vec![call(&["ccting"], &["worktree", "add", "../wt"]), call(&["ccting"], &["hash-object", "-w", "a.rs"])],
            vec![
                assertion("9b1", true, "2 git calls from ccting seen by the shim", "parity", SHIM),
                assertion("9b2", false, &format!("{BY_DESIGN}none; {CALLERS}; {SPAWNS}; 2 calls outside ccvcslib: git \
                    worktree add ../wt (a write: server spec rule 19); git hash-object -w a.rs (a write: server spec rule \
                    19)"), "sync, server", CALLER_SITES),
            ]),
        ("all three outside kinds: owners distinct in order, site the crates/vcs spawn", kernel(),
            vec![
                call(&["ccting"], &["blame", "a.rs"]),
                call(&["ccting"], &["commit", "-q"]),
                call(&["ccting"], &["config", "--bool", "core.sparseCheckout"]),
            ],
            vec![
                assertion("9b1", true, "3 git calls from ccting seen by the shim", "parity", SHIM),
                assertion("9b2", false, &format!("{BY_DESIGN}none; {CALLERS}; {SPAWNS}; 3 calls outside ccvcslib: git \
                    blame a.rs ({UNATTRIBUTED}); git commit -q (a write: server spec rule 19); git config --bool \
                    core.sparseCheckout (crates/vcs)"), "sync, server, unknown", "crates/vcs/src/spawn_git.rs:7"),
            ]),
        ("a write and an unattributed call: the write's site", kernel(),
            vec![call(&["ccting"], &["blame", "a.rs"]), call(&["ccting"], &["init"])],
            vec![
                assertion("9b1", true, "2 git calls from ccting seen by the shim", "parity", SHIM),
                assertion("9b2", false, &format!("{BY_DESIGN}none; {CALLERS}; {SPAWNS}; 2 calls outside ccvcslib: git \
                    blame a.rs ({UNATTRIBUTED}); git init (a write: server spec rule 19)"), "sync, server, unknown",
                    CALLER_SITES),
            ]),
        ("two crates/vcs spawns: the site joins them", two_spawns,
            vec![call(&["ccting"], &["config", "--bool", "core.sparseCheckout"])],
            vec![
                assertion("9b1", true, "1 git calls from ccting seen by the shim", "parity", SHIM),
                assertion("9b2", false, &format!("{BY_DESIGN}none; {CALLERS}; crates/vcs git spawns in the source: \
                    crates/vcs/src/spawn_git.rs:7, crates/vcs/src/other.rs:12; 1 calls outside ccvcslib: git config --bool \
                    core.sparseCheckout (crates/vcs)"), "sync",
                    "crates/vcs/src/spawn_git.rs:7, crates/vcs/src/other.rs:12"),
            ]),
        ("kernel gone: crates/vcs's former calls read as ccvcslib", distractors(),
            vec![
                call(&["ccting"], &["--literal-pathspecs", "ls-files", "--", "a.rs"]),
                call(&["ccting"], &["config", "--bool", "core.sparseCheckout"]),
            ],
            vec![
                assertion("9b1", true, "2 git calls from ccting seen by the shim", "parity", SHIM),
                assertion("9b2", true, &format!("{BY_DESIGN}config 1, ls-files 1; {CALLERS}; {NO_SPAWNS}"), "", ""),
            ]),
        ("kernel gone with an unattributed call", distractors(),
            vec![
                call(&["ccting"], &["config", "--bool", "core.sparseCheckout"]),
                call(&["ccting"], &["blame", "a.rs"]),
            ],
            vec![
                assertion("9b1", true, "2 git calls from ccting seen by the shim", "parity", SHIM),
                assertion("9b2", false, &format!("{BY_DESIGN}config 1; {CALLERS}; {NO_SPAWNS}; 1 calls outside ccvcslib: \
                    git blame a.rs ({UNATTRIBUTED})"), "unknown", "unknown"),
            ]),
    ] {
        assert_eq!(judge_git_calls(&calls, &sites), want, "{case}");
    }
}

case_table! {
    zut_judge_git_calls,
}

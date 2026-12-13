//! Traces a git call to the code that asks it, by its arguments.
use super::Attribution;

/// The argument starts of crates/vcs's own two calls: `ls-files` under `--literal-pathspecs`, and
/// `config --bool core.sparseCheckout`. ccvcslib v0.6.8 (the tag Cargo.toml's ccvcslib line pins) runs neither, so
/// they are crates/vcs's while the scanned source holds a production crates/vcs git spawn.
const CRATES_VCS_CALLS: [&[&str]; 2] =
    [&["--literal-pathspecs", "ls-files"], &["config", "--bool", "core.sparseCheckout"]];

/// The git subcommands that write the repository whatever follows them; is_write decides the subcommands that write
/// only in some forms. A write fails 9b2 whoever runs it (server spec rule 19: Tessera never writes version control),
/// so ccvcslib's own writes are listed here, not as reads.
const WRITE_SUBCOMMANDS: [&str; 15] = [
    "add", "commit", "checkout", "update-index", "init", "clone", "read-tree", "checkout-index", "write-tree",
    "commit-tree", "update-ref", "restore", "fetch", "push", "maintenance",
];

/// The subcommands that write when the first argument after them is one of the listed words.
const WRITE_WHEN_FIRST: [(&str, &[&str]); 3] = [
    ("sparse-checkout", &["set", "add", "disable", "init", "reapply"]),
    ("remote", &["add", "rename", "remove", "rm", "set-head", "set-branches", "set-url", "prune", "update"]),
    ("hook", &["run"]),
];

/// The reads ccvcslib v0.6.8 runs, counted whatever follows once is_write has taken the writes it knows. `config`
/// counts as a read in any form is_write does not take; ccvcslib v0.6.8 runs only its read forms (`config --get`,
/// `--get-regexp`, `--type=bool --get`). is_ccvcslib_read adds the conditional reads: `remote get-url`,
/// `sparse-checkout list` and `check-rules`, `symbolic-ref` when it does not write, and `replay -h`.
const CCVCSLIB_READS: [&str; 24] = [
    "rev-parse", "ls-files", "ls-tree", "ls-remote", "status", "diff", "show", "cat-file", "hash-object", "config",
    "check-ignore", "worktree", "rev-list", "merge-base", "diff-tree", "diff-index", "log", "for-each-ref",
    "show-ref", "check-ref-format", "version", "patch-id", "range-diff", "interpret-trailers",
];

/// CratesVcs when `crates_vcs` (the scanned source holds a production crates/vcs git spawn) and `args` start as one of
/// crates/vcs's own calls; else Write with the subcommand when the call writes; else Ccvcslib with the subcommand
/// when it is a read ccvcslib runs; else Unattributed. The subcommand is the first argument after the global options
/// ccvcslib v0.6.8 passes: each `-c <value>` pair and `--literal-pathspecs` (git_track_paths_with_kinds.rs:62),
/// `--no-pager` (git_listing_size.rs:17) and `--attr-source=<x>` (git_merge_trees.rs:31).
pub fn attribute_git_call(args: &[String], crates_vcs: bool) -> Attribution {
    if crates_vcs
        && CRATES_VCS_CALLS
            .iter()
            .any(|start| args.len() >= start.len() && start.iter().zip(args).all(|(s, a)| *s == a.as_str()))
    {
        return Attribution::CratesVcs;
    }
    let mut rest = args.iter().map(String::as_str);
    let subcommand = loop {
        match rest.next() {
            Some("-c") => {
                rest.next();
            }
            Some("--literal-pathspecs" | "--no-pager") => {}
            Some(option) if option.starts_with("--attr-source=") => {}
            other => break other,
        }
    };
    let tail: Vec<&str> = rest.collect();
    match subcommand {
        Some(name) if is_write(name, &tail) => Attribution::Write(name.to_string()),
        Some(name) if is_ccvcslib_read(name, &tail) => Attribution::Ccvcslib(name.to_string()),
        _ => Attribution::Unattributed,
    }
}

/// Whether git `subcommand` with the arguments after it, `tail`, writes the repository. `replay -h` prints usage
/// and exits before anything runs.
fn is_write(subcommand: &str, tail: &[&str]) -> bool {
    if let Some((_, words)) = WRITE_WHEN_FIRST.iter().find(|(name, _)| *name == subcommand) {
        return tail.first().is_some_and(|first| words.contains(first));
    }
    match subcommand {
        "worktree" => tail.first() != Some(&"list"),
        "hash-object" => tail.contains(&"-w"),
        "merge-tree" => tail.contains(&"--write-tree"),
        "replay" => !tail.contains(&"-h"),
        "interpret-trailers" => tail.contains(&"--in-place"),
        "symbolic-ref" => symbolic_ref_writes(tail),
        other => WRITE_SUBCOMMANDS.contains(&other),
    }
}

/// Whether git `subcommand` with `tail` is a read ccvcslib v0.6.8 runs, once is_write has said it does not write.
fn is_ccvcslib_read(subcommand: &str, tail: &[&str]) -> bool {
    let first = tail.first().copied();
    match subcommand {
        "remote" => first == Some("get-url"),
        "sparse-checkout" => matches!(first, Some("list" | "check-rules")),
        "symbolic-ref" | "replay" => true,
        other => CCVCSLIB_READS.contains(&other),
    }
}

/// Whether `symbolic-ref` with `tail` writes: it deletes with `-d` or `--delete`, and sets a ref given two
/// positional arguments.
fn symbolic_ref_writes(tail: &[&str]) -> bool {
    tail.iter().any(|a| matches!(*a, "-d" | "--delete")) || positional_count(tail) >= 2
}

/// The arguments in `tail` that are not options; the argument after `-m` is its value.
fn positional_count(tail: &[&str]) -> usize {
    let mut args = tail.iter();
    let mut count = 0;
    while let Some(arg) = args.next() {
        if *arg == "-m" {
            args.next();
        } else if !arg.starts_with('-') {
            count += 1;
        }
    }
    count
}

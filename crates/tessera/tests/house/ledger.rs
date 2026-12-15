//! Each entry names one dependency or one depth limit. Deleted entries cannot fund other edges.
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

type Entries = BTreeSet<String>;

fn append(entries: &mut Entries, text: &str) {
    for line in text.lines() {
        let (key, reason) = line.split_once(" | ").expect("each exception needs a reason");
        assert!(!reason.trim().is_empty(), "missing reason for {key}");
        assert!(entries.insert(key.into()), "duplicate exception {key}");
    }
}

pub(super) fn read() -> Entries {
    let mut entries = Entries::new();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/house/debt");
    for file in fs::read_dir(dir).unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_some_and(|e| e == "allow") {
            append(&mut entries, &fs::read_to_string(path).unwrap());
        }
    }
    entries
}

pub(super) fn shrinks(old: &Entries, current: &Entries) -> bool {
    current.difference(old).all(|key| {
        let Some(rest) = key.strip_prefix("depth ") else { return false };
        let (name, depth) = rest.split_once(' ').unwrap();
        let prefix = format!("depth {name} ");
        old.iter().filter_map(|s| s.strip_prefix(&prefix))
            .any(|d| d.parse::<usize>().unwrap() > depth.parse::<usize>().unwrap())
    })
}

fn git(args: &[&str]) -> String {
    let result = Command::new("git").current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(args).output().expect("read the previous dependency exceptions");
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    String::from_utf8(result.stdout).unwrap()
}

// Check the working tree and the most recent committed change, including in a clean CI checkout.
// Before the first commit and in source archives the checked-in list and graph must still agree.
pub(super) fn history(current: &Entries) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
    if !root.join(".git").exists() {
        return;
    }
    let revisions = git(&["log", "-2", "--format=%H", "--", "tests/house/debt"]);
    for revision in revisions.lines() {
        let mut old = Entries::new();
        append(&mut old, &git(&["grep", "-h", ".", revision, "--", "tests/house/debt/*.allow"]));
        assert!(shrinks(&old, current), "the allowlist grew since {revision}");
    }
}

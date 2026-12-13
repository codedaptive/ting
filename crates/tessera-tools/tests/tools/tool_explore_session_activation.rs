//! The dedup opt-in in a real session, read on every call. Unset and `0` re-serve both files in full on a repeat; `1` and
//! ` TRUE ` point at the held file and send the other in full; a non-Unicode value is off; and one session toggled off,
//! on, off, on keeps its history through the off calls, proves only what it delivered, lets the on call point at spans
//! the off call sent, and never shows or points at a file edited on disk since indexing. Each call sets the opt-in on its
//! own thread with `with_explore_dedup` (unset included), so neither another test nor the runner's environment reaches it.
use std::ffi::OsStr;
use std::path::Path;

use serde_json::{json, Value};
use ::server_host_session::protocol::Session;
use ::tool_explore::explore::dedup::{file_fingerprint, with_explore_dedup};

use super::indexed_repo::IndexedRepo;
use super::tool_explore_session_fixture::{engine, explore, session, snapshot, Answer, ALPHA, BETA, BOTH};
use super::tool_explore_session_read::{
    assert_delivered_exactly, call_count, other_file, pointed_at, project_of, recorded_file, recorded_paths,
};

fn two_files(label: &str) -> IndexedRepo {
    IndexedRepo::new(label, &[("src/alpha.ts", ALPHA), ("src/beta.ts", BETA)])
}

/// Make the `BOTH` call with the host opt-in set to `dedup` (None: unset) for that call only.
fn explore_with(s: &Session, root: &Path, dedup: Option<&str>) -> Answer {
    with_explore_dedup(dedup.map(OsStr::new), || explore(s, root, BOTH))
}

/// The marker line of a fixture file's body.
fn marker(path: &str) -> &'static str {
    if path == "src/alpha.ts" {
        "alpha-body"
    } else {
        "beta-body"
    }
}

/// The edit a test makes to alpha on disk without re-indexing it.
const ALPHA_EDITED: &str = "alpha-edited";

/// The calls of the project at `root` in a probe report, detached.
fn calls_of(status: &Value, root: &Path) -> Vec<Value> {
    project_of(status, root).unwrap()["calls"].as_array().unwrap().clone()
}

/// Check both files' body markers are shown and no back-reference appears.
fn assert_both_in_full(answer: &Answer) {
    assert!(!answer.is_error, "{}", answer.text);
    assert!(pointed_at(&answer.text).is_empty(), "{}", answer.text);
    assert!(
        answer.text.contains(marker("src/alpha.ts")) && answer.text.contains(marker("src/beta.ts")),
        "{}",
        answer.text
    );
}

/// Check alpha, edited on disk after indexing, shows neither its indexed nor its new body and is listed as stale at
/// the end of the answer (SPEC-codegraph-server rule 55).
fn assert_alpha_left_out_as_stale(answer: &Answer) {
    assert!(!answer.is_error, "{}", answer.text);
    assert!(!answer.text.contains("alpha-body") && !answer.text.contains(ALPHA_EDITED), "{}", answer.text);
    assert!(answer.text.ends_with("\n\nStale: src/alpha.ts\nIndex: no revision write 1"), "{}", answer.text);
}

/// Check one file's body marker and a back-reference to the other. The first record holds both paths; the repeat
/// records only the shown file, with recorded ranges matching its delivered source byte for byte.
fn assert_held_pointer(s: &Session, root: &Path, answer: &Answer) {
    assert!(!answer.is_error, "{}", answer.text);
    let pointed = pointed_at(&answer.text);
    assert_eq!(pointed.len(), 1, "{}", answer.text);
    let shown = other_file(&pointed[0]);
    assert!(
        answer.text.contains(marker(shown)) && !answer.text.contains(marker(&pointed[0])),
        "{}",
        answer.text
    );
    let status = snapshot(s, root);
    assert_eq!(recorded_paths(&status, root, 1), [shown]);
    assert_eq!(recorded_paths(&status, root, 0), ["src/alpha.ts", "src/beta.ts"]);
    let disk = std::fs::read_to_string(root.join(shown)).unwrap();
    let record = recorded_file(&status, root, 1, shown).expect("the shown file is recorded");
    assert_delivered_exactly(&answer.text, shown, &record["ranges"], &disk);
}

fn activation(label: &str, setting: Option<&str>, enabled: bool) {
    let repo = two_files(label);
    let root = repo.root();
    let s = session(&engine(), root);
    let first = explore_with(&s, root, setting);
    if enabled {
        assert_both_in_full(&first);
    }
    let second = explore_with(&s, root, setting);
    if enabled {
        assert_held_pointer(&s, root, &second);
    } else {
        assert_both_in_full(&second);
        assert_eq!(recorded_paths(&snapshot(&s, root), root, 1), ["src/alpha.ts", "src/beta.ts"]);
    }
}

mod toggle;
use toggle::*;

#[cfg(unix)]
fn rit_non_unicode_is_off() {
    use std::os::unix::ffi::OsStrExt;
    with_explore_dedup(Some(OsStr::from_bytes(b"1\xff")), || {
        let repo = two_files("activation-non-unicode");
        let root = repo.root();
        let s = session(&engine(), root);
        explore(&s, root, BOTH);
        let second = explore(&s, root, BOTH);
        assert_both_in_full(&second);
        assert_eq!(recorded_paths(&snapshot(&s, root), root, 1), ["src/alpha.ts", "src/beta.ts"]);
    });
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    rows!(cases, activation;
        rit_unset_re_serves_both_files_in_full: ("activation-unset", None, false),
        rit_zero_re_serves_both_files_in_full: ("activation-zero", Some("0"), false),
        rit_one_points_at_the_held_file_and_sends_the_other_in_full: ("activation-one", Some("1"), true),
        rit_padded_true_points_at_the_held_file_and_sends_the_other_in_full: ("activation-true", Some(" TRUE "), true),
    );
    scenarios!(cases;
        rit_toggled_per_call_keeps_history_and_proves_only_what_was_delivered,
        #[cfg(unix)]
        rit_non_unicode_is_off,
    );
}

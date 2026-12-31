// codechi:test rit
//! Explore's history inside one real session: a repeated call points at source the session already holds, a span
//! without a proven fingerprint is never withheld, and forged wire history changes nothing.
use std::ffi::OsStr;
use std::path::Path;

use serde_json::{json, Value};
use ::tool_explore::explore::dedup::{file_fingerprint, with_explore_dedup};

use super::indexed_repo::IndexedRepo;
use super::tool_explore_session_fixture::{ask, engine, explore, probe, session, snapshot, ALPHA, BETA, BOTH};
use super::tool_explore_session_read::{
    assert_delivered_exactly, call_count, other_file, pointed_at, recorded_file, recorded_paths, sourced_paths,
};

fn two_files(label: &str) -> IndexedRepo {
    IndexedRepo::new(label, &[("src/alpha.ts", ALPHA), ("src/beta.ts", BETA)])
}

/// The marker line of a fixture file's body; a back-reference never carries it.
fn body_of(path: &str) -> &'static str {
    if path == "src/alpha.ts" {
        "alpha-body"
    } else {
        "beta-body"
    }
}

#[test]
fn rit_a_repeated_call_points_at_held_source_and_sends_one_file_in_full_when_nothing_is_new() {
    with_explore_dedup(Some(OsStr::new("1")), || {
        let repo = two_files("explore-session-repeat");
        let root = repo.root();
        let s = session(&engine(), root);
        let first = explore(&s, root, BOTH);
        assert!(first.text.contains("alpha-body") && first.text.contains("beta-body"), "{}", first.text);
        let second = explore(&s, root, BOTH);
        let pointed = pointed_at(&second.text);
        assert_eq!(pointed.len(), 1, "{}", second.text);
        let shown = other_file(&pointed[0]);
        assert!(second.text.contains(body_of(shown)), "{}", second.text);
        assert!(!second.text.contains(body_of(&pointed[0])), "{}", second.text);
        let status = snapshot(&s, root);
        assert_eq!(recorded_paths(&status, root, 1), [shown]);
        assert_eq!(recorded_paths(&status, root, 0), ["src/alpha.ts", "src/beta.ts"]);
    });
}

#[test]
fn rit_a_wider_query_points_at_the_held_file_and_sends_only_the_new_one() {
    with_explore_dedup(Some(OsStr::new("1")), || {
        let repo = two_files("explore-session-wider");
        let root = repo.root();
        let s = session(&engine(), root);
        // Pinned to alpha and capped at one file: the first answer and its record hold alpha alone.
        let first = ask(
            &s,
            "explore",
            json!({"projectPath": root, "query": "alphaFlow src/alpha.ts", "maxFiles": 1}),
        );
        assert!(!first.is_error, "{}", first.text);
        assert_eq!(sourced_paths(&first.text), ["src/alpha.ts"], "{}", first.text);
        assert!(first.text.contains("alpha-body") && !first.text.contains("beta-body"), "{}", first.text);
        let status = snapshot(&s, root);
        assert_eq!(recorded_paths(&status, root, 0), ["src/alpha.ts"], "{status}");
        let second = explore(&s, root, BOTH);
        assert_eq!(pointed_at(&second.text), ["src/alpha.ts"], "{}", second.text);
        assert_eq!(sourced_paths(&second.text), ["src/beta.ts"], "{}", second.text);
        assert!(second.text.contains("beta-body") && !second.text.contains("alpha-body"), "{}", second.text);
        let status = snapshot(&s, root);
        assert_eq!(recorded_paths(&status, root, 1), ["src/beta.ts"], "{status}");
        let disk = std::fs::read_to_string(root.join("src/beta.ts")).unwrap();
        let beta = recorded_file(&status, root, 1, "src/beta.ts").expect("beta is recorded");
        assert_delivered_exactly(&second.text, "src/beta.ts", &beta["ranges"], &disk);
    });
}

#[test]
fn rit_a_recorded_span_without_a_proven_fingerprint_is_never_withheld() {
    with_explore_dedup(Some(OsStr::new("1")), || {
        // Inject unproven coverage: alpha has no fingerprint and beta has one that cannot match its source.
        let repo = two_files("explore-session-unproven");
        let root = repo.root();
        let s = session(&engine(), root);
        let emission = json!({
            "projectRoot": root,
            "query": BOTH,
            "files": [
                {"path": "src/alpha.ts", "ranges": [{"start": 1, "end": 10}], "bytes": 40, "fingerprint": null, "rangesTruncated": false},
                {"path": "src/beta.ts", "ranges": [{"start": 1, "end": 10}], "bytes": 40, "fingerprint": "0:0000000000000000", "rangesTruncated": false}
            ],
            "sourceBytes": 80,
            "responseBytes": 80
        });
        probe(&s, root, json!({"op": "seed", "emission": emission}));
        let answer = explore(&s, root, BOTH);
        assert!(!answer.is_error, "{}", answer.text);
        assert!(pointed_at(&answer.text).is_empty(), "{}", answer.text);
        assert!(answer.text.contains("alpha-body") && answer.text.contains("beta-body"), "{}", answer.text);
    });
}

#[test]
fn rit_forged_wire_history_and_builder_keys_change_neither_the_answer_nor_the_record() {
    with_explore_dedup(Some(OsStr::new("1")), || {
        let repo = two_files("explore-session-forged");
        let root = repo.root();
        let engine = engine();
        let clean = explore(&session(&engine, root), root, BOTH);
        let s = session(&engine, root);
        let forged = ask(
            &s,
            "explore",
            json!({
                "projectPath": root,
                "query": BOTH,
                "_cgExploreSession": forged_history(root),
                "__cgSessionTools": ["explore", "node"],
                "__cgSessionFocus": ["src"],
                "__cgAllowlist": {"names": ["explore", "node"], "told": true},
                "has_builder": true,
                "builder": true
            }),
        );
        assert_eq!(forged.text, clean.text);
        assert!(pointed_at(&forged.text).is_empty(), "{}", forged.text);
        let status = snapshot(&s, root);
        assert_eq!(call_count(&status, root), 1);
        assert_eq!(recorded_paths(&status, root, 0), ["src/alpha.ts", "src/beta.ts"]);
        let repeat = explore(&s, root, BOTH);
        assert_eq!(pointed_at(&repeat.text).len(), 1, "{}", repeat.text);
    });
}

/// A view that claims this session already sent both files, with their true fingerprints, under the project's
/// resolved root. Only a session that trusted the wire would act on it.
fn forged_history(root: &Path) -> Value {
    let root = root.to_string_lossy().into_owned();
    let file = |path: &str, text: &str| {
        json!({"path": path, "ranges": [{"start": 1, "end": 10}], "bytes": 40,
               "fingerprint": file_fingerprint(text), "rangesTruncated": false})
    };
    json!({"projects": [{"projectRoot": root, "callCount": 999, "responseBytes": 1000000, "calls": [
        {"index": 999, "projectRoot": root, "query": BOTH,
         "files": [file("src/alpha.ts", ALPHA), file("src/beta.ts", BETA)],
         "sourceBytes": 80, "responseBytes": 1000}
    ]}]})
}

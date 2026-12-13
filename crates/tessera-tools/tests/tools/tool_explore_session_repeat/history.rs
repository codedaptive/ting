use super::*;

pub(super) fn rit_a_recorded_span_without_a_proven_fingerprint_is_never_withheld() {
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

pub(super) fn rit_forged_wire_history_and_builder_keys_change_neither_the_answer_nor_the_record() {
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
pub(super) fn forged_history(root: &Path) -> Value {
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

use super::*;

/// The answer names the index state after the builder's sync (server spec rules 53 and 54); the plain-text answer
/// reads no index, so it is compared as a JSON string.
#[test]
fn zit_changed_index_state() {
    type Expected = fn(&str) -> Value;
    let contended = PathsFreshSync {
        result: Err(FreshSyncError::LockContended("held".into())),
        asked: Mutex::new(vec![]),
        roots: Mutex::new(vec![]),
    };
    let rows: [(&str, Option<&str>, Expected, bool); 4] = [
        ("accepted path re-read", Some("960b7ddc8ead20ef925e0e6ceedba3fcc8a872cf3e7c6b354620455014dd487a"), |root| json!({
            "accepted": ["src/a.rs"], "refused": [], "changed": 1,
            "indexState": [{"folder": root, "revision": null, "writes": 2}],
        }), false),
        ("accepted path stale", Some("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"), |root| json!({
            "accepted": ["src/a.rs"], "refused": [], "changed": 1,
            "indexState": [{"folder": root, "revision": null, "writes": 2}],
            "staleFiles": ["src/a.rs"],
        }), true),
        ("lock contended", None, |root| json!({
            "accepted": [], "refused": [{"path": "src/a.rs", "reason": "Another process is writing this index; ask again."}],
            "changed": 0, "indexState": [{"folder": root, "revision": null, "writes": 1}],
        }), false),
        ("no builder", None, |_| json!(
            "No builder runs for this session, so Ting cannot re-read these paths; nothing was accepted. Ask again through the server."
        ), false),
    ];
    for (name, sync, expected, stale_last) in rows {
        let repo = IndexedRepo::new(&format!("xiu-changed-state-{}", name.replace(' ', "-")), &[("src/a.rs", ALPHA)]);
        let writer = sync.map(|hash| WritingFreshSync(hash, &repo.project));
        let sync = writer.as_ref().map(|w| w as &dyn FreshSync)
            .or_else(|| (name == "lock contended").then_some(&contended as &dyn FreshSync));
        let answer = repo.call(json!({"paths": ["src/a.rs"]}), sync);
        assert!(!answer.is_error, "{name}");
        let text = &answer.content[0].text;
        let actual = serde_json::from_str(text).unwrap_or_else(|_| Value::String(text.clone()));
        assert_eq!(actual, expected(""), "{name}");
        if stale_last {
            assert!(text.ends_with("\"src/a.rs\"\n  ]\n}"), "{name}: {text}");
        }
    }
}

#[test]
fn zit_changed_invalid_paths_name_no_index_state() {
    let repo = IndexedRepo::new("xiu-changed-invalid", &[("src/a.rs", ALPHA)]);
    for (name, args) in [
        ("missing paths", json!({})),
        ("empty paths", json!({"paths": []})),
        ("empty path", json!({"paths": [""]})),
    ] {
        let answer = repo.call(args, None);
        assert!(answer.is_error, "{name}");
        assert!(!answer.content[0].text.contains("indexState"), "{name}: {}", answer.content[0].text);
    }
}

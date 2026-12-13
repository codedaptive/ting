use super::*;

#[test]
fn zit_changed_json_answers() {
    let repo = IndexedRepo::new("xiu-changed-json", &[("src/a.rs", "fn a() {}\n")]);
    // The fake builder writes nothing, so every answer names the index as the repo made it: one finished job, no
    // revision.
    let state = json!([{"folder": repo.root().to_string_lossy(), "revision": null, "writes": 1}]);
    for (name, paths, result, expected) in [
        (
            "accepted",
            vec!["src/a.rs", "src/b.rs"],
            Ok(PathsSync {
                accepted: vec!["src/a.rs".into(), "src/b.rs".into()],
                refused: vec![],
                changed: 2,
            }),
            json!({"accepted": ["src/a.rs", "src/b.rs"], "refused": [], "changed": 2, "indexState": state.clone()}),
        ),
        (
            "refusal reasons",
            vec!["src/a.rs", "../outside.rs", "image.png", "ignored.rs"],
            Ok(PathsSync {
                accepted: vec!["src/a.rs".into()],
                refused: vec![
                    RefusedPath { path: "../outside.rs".into(), reason: RefusalReason::OutsideRoot },
                    RefusedPath { path: "image.png".into(), reason: RefusalReason::NotIndexable },
                    RefusedPath { path: "ignored.rs".into(), reason: RefusalReason::Ignored },
                ],
                changed: 1,
            }),
            json!({"accepted": ["src/a.rs"], "refused": [
                {"path": "../outside.rs", "reason": "This path is outside the project's folder."},
                {"path": "image.png", "reason": "Ting does not index this kind of file."},
                {"path": "ignored.rs", "reason": "The project's ignore rules leave this path out of the index."}
            ], "changed": 1, "indexState": state.clone()}),
        ),
        (
            "lock contended",
            vec!["src/b.rs", "src/a.rs"],
            Err(FreshSyncError::LockContended("held".into())),
            json!({"accepted": [], "refused": [
                {"path": "src/b.rs", "reason": "Another process is writing this index; ask again."},
                {"path": "src/a.rs", "reason": "Another process is writing this index; ask again."}
            ], "changed": 0, "indexState": state.clone()}),
        ),
    ] {
        tool_protocol::contracts::fresh_sync::paths(
            &PathsFreshSync { result: result.clone(), asked: Mutex::default(), roots: Mutex::default() },
            repo.root(), &paths.iter().map(|p| p.to_string()).collect::<Vec<_>>(), result.clone(),
        );
        tool_protocol::contracts::fresh_sync::immediate(&WritingFreshSync("unused"), repo.root(), Ok(0));
        let sync = PathsFreshSync { result, asked: Mutex::new(vec![]), roots: Mutex::new(vec![]) };
        let answer = repo.call(&changed_tool(), json!({"paths": paths}), Some(&sync));
        assert!(!answer.is_error, "{name}");
        let actual: Value = serde_json::from_str(&answer.content[0].text).unwrap();
        assert_eq!(actual, expected, "{name}");
        assert_eq!(*sync.asked.lock().unwrap(), vec![paths], "{name}");
        assert_eq!(*sync.roots.lock().unwrap(), vec![repo.root().to_path_buf()], "{name}");
    }
}

#[test]
fn incomplete_index_changed_json_answers() {
    let repo = IndexedRepo::new("xiu-changed-incomplete", &[("src/a.rs", ALPHA)]);
    let sync = PathsFreshSync {
        result: Ok(PathsSync { accepted: vec!["src/a.rs".into()], refused: vec![], changed: 1 }),
        asked: Mutex::new(vec![]),
        roots: Mutex::new(vec![]),
    };
    let mut failures = Vec::new();
    for (incomplete, state) in [(false, "complete"), (true, "incomplete")] {
        if incomplete {
            Store::open_writer(&database_path(repo.root())).unwrap().begin_index_job(1000).unwrap();
        }
        let answer = repo.call(&changed_tool(), json!({"paths": ["src/a.rs"]}), Some(&sync));
        let text = &answer.content[0].text;
        let parsed = serde_json::from_str::<Value>(text);
        let ok = parsed.as_ref().is_ok_and(|value| {
            let completeness = value.get("completeness");
            let index = value.get("indexState").is_some();
            if incomplete {
                completeness == Some(&json!({"complete":false,"reasons":[{"kind":"incomplete-index","detail":"the index's last build or sync did not finish"}]}))
                    && text.find("\"completeness\"").zip(text.find("\"indexState\"")).is_some_and(|(a, b)| a < b) && index
            } else {
                completeness.is_none() && index
            }
        });
        if answer.is_error || !ok {
            failures.push(format!("changed/{state}: {text:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn zit_changed_plain_text_answers() {
    let repo = IndexedRepo::new("xiu-changed-text", &[("src/a.rs", "fn a() {}\n")]);
    for (name, result, expected) in [
        ("bare", None,
            "No builder runs for this session, so Ting cannot re-read these paths; nothing was accepted. Ask again through the server."),
        ("no builder", Some(Err(FreshSyncError::NoBuilder)),
            "No builder runs for this session, so Ting cannot re-read these paths; nothing was accepted. Ask again through the server."),
        ("failed", Some(Err(FreshSyncError::Failed("builder down".into()))),
            "The builder could not re-read these paths (builder down); nothing was accepted. Ask again."),
    ] {
        let sync = result.map(|result| PathsFreshSync {
            result, asked: Mutex::new(vec![]), roots: Mutex::new(vec![]),
        });
        let answer = repo.call(&changed_tool(), json!({"paths": ["src/a.rs"]}),
            sync.as_ref().map(|sync| sync as &dyn FreshSync));
        assert!(!answer.is_error, "{name}");
        assert_eq!(answer.content[0].text, expected, "{name}");
        if let Some(sync) = sync {
            assert_eq!(*sync.asked.lock().unwrap(), vec![vec!["src/a.rs"]], "{name}");
            assert_eq!(*sync.roots.lock().unwrap(), vec![repo.root().to_path_buf()], "{name}");
        }
    }
}

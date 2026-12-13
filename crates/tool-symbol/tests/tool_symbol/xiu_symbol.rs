use ::tool_protocol::FreshSyncError;
use serde_json::{json, Value};

use crate::indexed_repo::IndexedRepo;
use crate::xiu_session::{
    call, symbol_tool, symbols_in_tool, text, MissedFreshSync, SyncingFreshSync, ALPHA, ALPHA_HASH, SHIFTED,
    SHIFTED_HASH,
};

/// The `indexState` of an answer from `repo`'s one index (server spec rule 53): its root, no revision (the test repos
/// have no version control), and `writes` finished jobs (rule 52: the build, plus one per catch-up that wrote).
pub fn index_state(repo: &IndexedRepo, writes: u64) -> Value {
    json!([{"folder": repo.root(), "revision": null, "writes": writes}])
}

#[test]
fn zit_symbol_single_match() {
    let repo = IndexedRepo::new("xiu-symbol-single", &[("src/a.rs", ALPHA)]);
    tool_protocol::contracts::fresh_sync::immediate(&SyncingFreshSync::default(), repo.root(), Ok(0));
    tool_protocol::contracts::fresh_sync::immediate(&MissedFreshSync::new(Ok(0)), repo.root(), Ok(0));
    for (name, query, expected) in [(
        "by-name",
        "alpha",
        json!({"id":"src/a.rs::alpha", "name":"alpha", "kind":"function",
            "file":"src/a.rs", "start_line":1, "end_line":1, "start_byte":0, "end_byte":13,
            "hash":ALPHA_HASH, "source":"fn alpha() {}", "indexState":index_state(&repo, 1)}),
    )] {
        let answer: Value = serde_json::from_str(&text(&repo, &symbol_tool(), json!({"symbol":query}), None)).unwrap();
        assert_eq!(answer, expected, "{name}");
    }
}

#[test]
fn zit_symbol_candidates() {
    let repo = IndexedRepo::new("xiu-symbol-candidates", &[("src/a.rs", ALPHA), ("src/b.rs", ALPHA)]);
    let mut answer: Value =
        serde_json::from_str(&text(&repo, &symbol_tool(), json!({"symbol":"alpha"}), None)).unwrap();
    answer["candidates"]
        .as_array_mut()
        .unwrap()
        .sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    assert_eq!(
        answer,
        json!({"candidates":[
        {"id":"src/a.rs::alpha", "name":"alpha", "kind":"function", "file":"src/a.rs", "start_line":1,
         "end_line":1, "start_byte":0, "end_byte":13, "hash":ALPHA_HASH},
        {"id":"src/b.rs::alpha", "name":"alpha", "kind":"function", "file":"src/b.rs", "start_line":1,
         "end_line":1, "start_byte":0, "end_byte":13, "hash":ALPHA_HASH}
    ], "indexState":index_state(&repo, 1)})
    );
}

#[test]
fn zit_symbol_id_and_qualified_name() {
    let repo = IndexedRepo::new(
        "xiu-symbol-id",
        &[("src/a.rs", "struct Widget;\nimpl Widget {\n    fn work(&self) {}\n}\n")],
    );
    let expected = json!({"id":"src/a.rs::Widget::work", "name":"work", "kind":"method", "file":"src/a.rs",
        "start_line":3, "end_line":3, "start_byte":33, "end_byte":50,
        "hash":"5daa447f794831bc16eea6d801c8db6bab21a3e6362f07686b3c42de70ee5e79", "source":"fn work(&self) {}",
        "indexState":index_state(&repo, 1)});
    for (name, query) in [("id", "src/a.rs::Widget::work"), ("qualified-name", "Widget::work")] {
        let answer: Value = serde_json::from_str(&text(&repo, &symbol_tool(), json!({"symbol":query}), None)).unwrap();
        assert_eq!(answer, expected, "{name}");
    }
    let result = call(
        &repo,
        &symbol_tool(),
        json!({"symbol":"src/a.rs::Widget::missing"}),
        None,
    );
    assert!(!result.is_error);
    assert_eq!(
        serde_json::from_str::<Value>(&result.content[0].text).ok(),
        Some(json!({
            "candidates":[], "not_found":"No symbol named \"src/a.rs::Widget::missing\" in the index.",
            "indexState":index_state(&repo, 1)
        }))
    );
}

#[test]
fn zit_symbol_stale_caught_up() {
    let repo = IndexedRepo::new("xiu-symbol-caught-up", &[("src/a.rs", ALPHA)]);
    std::fs::write(repo.root().join("src/a.rs"), SHIFTED).unwrap();
    let sync = SyncingFreshSync::default();
    let answer: Value =
        serde_json::from_str(&text(&repo, &symbol_tool(), json!({"symbol":"alpha"}), Some(&sync))).unwrap();
    assert_eq!(
        answer,
        json!({"id":"src/a.rs::alpha", "name":"alpha", "kind":"function", "file":"src/a.rs",
        "start_line":3, "end_line":3, "start_byte":2, "end_byte":15, "hash":SHIFTED_HASH, "source":"fn alpha() {}",
        "indexState":index_state(&repo, 2)})
    );
    assert_eq!(*sync.0.lock().unwrap(), [repo.root().to_path_buf()]);
}

#[test]
fn zit_symbol_stale_past_bound() {
    for (name, result) in [
        ("failed", Some(Err(FreshSyncError::Failed("missed".into())))),
        ("contended", Some(Err(FreshSyncError::LockContended("held".into())))),
        ("zero", Some(Ok(0))),
        ("bare", None),
    ] {
        let repo = IndexedRepo::new(name, &[("src/a.rs", ALPHA)]);
        std::fs::write(repo.root().join("src/a.rs"), SHIFTED).unwrap();
        let missed = result.map(MissedFreshSync::new);
        let answer: Value = serde_json::from_str(&text(
            &repo,
            &symbol_tool(),
            json!({"symbol":"alpha"}),
            missed
                .as_ref()
                .map(|sync| sync as &dyn ::tool_protocol::FreshSync),
        ))
        .unwrap();
        assert_eq!(
            answer,
            json!({"id":"src/a.rs::alpha", "name":"alpha", "kind":"function", "file":"src/a.rs",
            "hash":SHIFTED_HASH, "stale":true, "indexState":index_state(&repo, 1), "staleFiles":["src/a.rs"]}),
            "{name}"
        );
        if let Some(sync) = missed {
            assert_eq!(*sync.roots.lock().unwrap(), [repo.root().to_path_buf()], "{name}");
        }
    }
}

mod id_catchup;

mod misses;

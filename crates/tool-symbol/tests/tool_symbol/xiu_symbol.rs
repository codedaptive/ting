// codechi:test rit
use ::server_core::protocol::FreshSyncError;
use serde_json::{json, Value};

use crate::indexed_repo::IndexedRepo;
use crate::xiu_session::{call, symbol_tool, symbols_in_tool, text, MissedFreshSync, SyncingFreshSync, ALPHA, ALPHA_HASH, SHIFTED, SHIFTED_HASH};

/// The `indexState` of an answer from `repo`'s one index (server spec rule 53): its root, no revision (the test repos
/// have no version control), and `writes` finished jobs (rule 52: the build, plus one per catch-up that wrote).
pub fn index_state(repo: &IndexedRepo, writes: u64) -> Value {
    json!([{"folder": repo.root(), "revision": null, "writes": writes}])
}

mod zit_symbol_index_state {
    use super::*;

    fn check(query: Value, kind: &str, stale: bool, refusal: bool) {
        let repo = IndexedRepo::new("symbol-state", &[("src/a.rs", ALPHA), ("src/b.rs", ALPHA)]);
        std::fs::write(repo.root().join("notes.xiuasset"), "asset content\n").unwrap();
        if stale {
            let path = repo.root().join("src/a.rs");
            let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
            std::fs::write(&path, "fn alphi() {}\n").unwrap();
            std::fs::OpenOptions::new().write(true).open(path).unwrap()
                .set_times(std::fs::FileTimes::new().set_modified(modified)).unwrap();
        }
        let result = call(&repo, &symbol_tool(), query, None);
        let text = &result.content[0].text;
        if refusal {
            assert!(!text.contains("\"indexState\""), "{text}");
            return;
        }
        assert!(!result.is_error, "{text}");
        let value: Value = serde_json::from_str(text).unwrap();
        assert!(value.get(kind).is_some(), "{text}");
        assert_eq!(value["indexState"], json!([{"folder":repo.root(), "revision":null, "writes":1}]), "{text}");
        assert!(text.starts_with("{\n  \""), "{text}");
        if stale {
            assert_eq!(value["completeness"], json!({"complete":false,"reasons":[{"kind":"stale","detail":"1 file differs on disk from the index: src/a.rs"}]}), "{text}");
            assert!(text.find("\"completeness\"").unwrap() < text.find("\"indexState\"").unwrap(), "{text}");
            assert_eq!(value["staleFiles"], json!(["src/a.rs"]), "{text}");
            assert!(text.ends_with("\"src/a.rs\"\n  ]\n}"), "{text}");
            assert!(text.rfind("\"indexState\"").unwrap() < text.rfind("\"staleFiles\"").unwrap());
        } else {
            assert!(value.get("staleFiles").is_none(), "{text}");
            assert!(text.rfind("\"indexState\"").unwrap() > text.rfind(&format!("\"{kind}\"")).unwrap());
            assert!(text.ends_with("  ]\n}"), "{text}");
        }
    }

    macro_rules! rows {
        ($( $name:ident: ($query:expr, $kind:expr, $stale:expr, $refusal:expr) ),+ $(,)?) => {
            $(#[test] fn $name() { check($query, $kind, $stale, $refusal); })+
        };
    }
    rows! {
        single: (json!({"symbol":"src/a.rs::alpha"}), "source", false, false),
        candidates: (json!({"symbol":"alpha"}), "candidates", false, false),
        not_found: (json!({"symbol":"absent_xyz"}), "not_found", false, false),
        not_indexed: (json!({"symbol":"notes.xiuasset::Foo"}), "not_indexed", false, false),
        no_file: (json!({"symbol":"src/missing.rs::alpha"}), "not_found", false, false),
        stale: (json!({"symbol":"src/a.rs::alpha"}), "stale", true, false),
        missing_argument: (json!({}), "", false, true),
        empty_argument: (json!({"symbol":""}), "", false, true),
    }
}

#[test]
fn zit_symbol_single_match() {
    let repo = IndexedRepo::new("xiu-symbol-single", &[("src/a.rs", ALPHA)]);
    for (name, query, expected) in [(
        "by-name", "alpha", json!({"id":"src/a.rs::alpha", "name":"alpha", "kind":"function",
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
    let mut answer: Value = serde_json::from_str(&text(&repo, &symbol_tool(), json!({"symbol":"alpha"}), None)).unwrap();
    answer["candidates"].as_array_mut().unwrap().sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    assert_eq!(answer, json!({"candidates":[
        {"id":"src/a.rs::alpha", "name":"alpha", "kind":"function", "file":"src/a.rs", "start_line":1,
         "end_line":1, "start_byte":0, "end_byte":13, "hash":ALPHA_HASH},
        {"id":"src/b.rs::alpha", "name":"alpha", "kind":"function", "file":"src/b.rs", "start_line":1,
         "end_line":1, "start_byte":0, "end_byte":13, "hash":ALPHA_HASH}
    ], "indexState":index_state(&repo, 1)}));
}

#[test]
fn zit_symbol_id_and_qualified_name() {
    let repo = IndexedRepo::new("xiu-symbol-id", &[("src/a.rs", "struct Widget;\nimpl Widget {\n    fn work(&self) {}\n}\n")]);
    let expected = json!({"id":"src/a.rs::Widget::work", "name":"work", "kind":"method", "file":"src/a.rs",
        "start_line":3, "end_line":3, "start_byte":33, "end_byte":50,
        "hash":"5daa447f794831bc16eea6d801c8db6bab21a3e6362f07686b3c42de70ee5e79", "source":"fn work(&self) {}",
        "indexState":index_state(&repo, 1)});
    for (name, query) in [("id", "src/a.rs::Widget::work"), ("qualified-name", "Widget::work")] {
        let answer: Value = serde_json::from_str(&text(&repo, &symbol_tool(), json!({"symbol":query}), None)).unwrap();
        assert_eq!(answer, expected, "{name}");
    }
    let result = call(&repo, &symbol_tool(), json!({"symbol":"src/a.rs::Widget::missing"}), None);
    assert!(!result.is_error);
    assert_eq!(serde_json::from_str::<Value>(&result.content[0].text).ok(), Some(json!({
        "candidates":[], "not_found":"No symbol named \"src/a.rs::Widget::missing\" in the index.",
        "indexState":index_state(&repo, 1)
    })));
}

#[test]
fn zit_symbol_stale_caught_up() {
    let repo = IndexedRepo::new("xiu-symbol-caught-up", &[("src/a.rs", ALPHA)]);
    std::fs::write(repo.root().join("src/a.rs"), SHIFTED).unwrap();
    let sync = SyncingFreshSync::default();
    let answer: Value = serde_json::from_str(&text(&repo, &symbol_tool(), json!({"symbol":"alpha"}), Some(&sync))).unwrap();
    assert_eq!(answer, json!({"id":"src/a.rs::alpha", "name":"alpha", "kind":"function", "file":"src/a.rs",
        "start_line":3, "end_line":3, "start_byte":2, "end_byte":15, "hash":SHIFTED_HASH, "source":"fn alpha() {}",
        "indexState":index_state(&repo, 2)}));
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
        let answer: Value = serde_json::from_str(&text(&repo, &symbol_tool(), json!({"symbol":"alpha"}),
            missed.as_ref().map(|sync| sync as &dyn ::server_core::protocol::FreshSync))).unwrap();
        assert_eq!(answer, json!({"id":"src/a.rs::alpha", "name":"alpha", "kind":"function", "file":"src/a.rs",
            "hash":SHIFTED_HASH, "stale":true,
            "completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"1 file differs on disk from the index: src/a.rs"}]},
            "indexState":index_state(&repo, 1), "staleFiles":["src/a.rs"]}), "{name}");
        if let Some(sync) = missed { assert_eq!(*sync.roots.lock().unwrap(), [repo.root().to_path_buf()], "{name}"); }
    }
}

enum IdCatchup {
    Caught,
    Failed,
    Contended,
    Zero,
    Bare,
}

fn check_symbol_id_catchup(label: &str, new_file: bool, mode: IdCatchup) {
    let repo = IndexedRepo::new(label, &[("src/a.rs", ALPHA)]);
    let (file, bytes, id, hash, fresh_answer) = if new_file {
        ("src/b.rs", "fn beta() {}\n", "src/b.rs::beta",
         "d248215ef33d0152847035d9896112659f89540d09c94c471a71f282ae923489",
         json!({"id":"src/b.rs::beta", "name":"beta", "kind":"function", "file":"src/b.rs",
             "start_line":1, "end_line":1, "start_byte":0, "end_byte":12,
             "hash":"d248215ef33d0152847035d9896112659f89540d09c94c471a71f282ae923489", "source":"fn beta() {}",
             "indexState":index_state(&repo, 2)}))
    } else {
        ("src/a.rs", "fn alpha() {}\nfn gamma() {}\n", "src/a.rs::gamma",
         "919ff75412f0cc2da796d76d241011f1431e2dc601b950c1906ddf2a547f1737",
         json!({"id":"src/a.rs::gamma", "name":"gamma", "kind":"function", "file":"src/a.rs",
             "start_line":2, "end_line":2, "start_byte":14, "end_byte":27,
             "hash":"919ff75412f0cc2da796d76d241011f1431e2dc601b950c1906ddf2a547f1737", "source":"fn gamma() {}",
             "indexState":index_state(&repo, 2)}))
    };
    std::fs::write(repo.root().join(file), bytes).unwrap();
    let syncing = SyncingFreshSync::default();
    let missed = match mode {
        IdCatchup::Failed => Some(MissedFreshSync::new(Err(FreshSyncError::Failed("missed".into())))),
        IdCatchup::Contended => Some(MissedFreshSync::new(Err(FreshSyncError::LockContended("held".into())))),
        IdCatchup::Zero => Some(MissedFreshSync::new(Ok(0))),
        _ => None,
    };
    let sync: Option<&dyn ::server_core::protocol::FreshSync> = match mode {
        IdCatchup::Caught => Some(&syncing),
        _ => missed.as_ref().map(|sync| sync as &dyn ::server_core::protocol::FreshSync),
    };
    let expected = match mode {
        IdCatchup::Caught => fresh_answer,
        _ if new_file => json!({"id":id, "file":file, "hash":hash, "stale":true,
            "completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"1 file differs on disk from the index: src/b.rs"}]},
            "indexState":index_state(&repo, 1), "staleFiles":["src/b.rs"]}),
        _ => json!({"id":id, "file":file, "hash":hash, "stale":true,
            "completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"1 file differs on disk from the index: src/a.rs"}]},
            "indexState":index_state(&repo, 1), "staleFiles":["src/a.rs"]}),
    };
    let answer = text(&repo, &symbol_tool(), json!({"symbol":id}), sync);
    assert_eq!(serde_json::from_str::<Value>(&answer).ok(), Some(expected), "{label}: {answer}");
    if let IdCatchup::Caught = mode {
        assert_eq!(*syncing.0.lock().unwrap(), [repo.root().to_path_buf()], "{label}");
    }
    if let Some(sync) = missed {
        assert_eq!(*sync.roots.lock().unwrap(), [repo.root().to_path_buf()], "{label}");
    }
}

macro_rules! id_catchup_rows {
    ($(($name:ident, $new_file:expr, $mode:ident)),+ $(,)?) => {
        $(#[test]
        fn $name() { check_symbol_id_catchup(stringify!($name), $new_file, IdCatchup::$mode); })+
    };
}

id_catchup_rows!(
    (zit_symbol_id_indexed_caught_up, false, Caught),
    (zit_symbol_id_indexed_failed, false, Failed),
    (zit_symbol_id_indexed_contended, false, Contended),
    (zit_symbol_id_indexed_zero, false, Zero),
    (zit_symbol_id_indexed_bare, false, Bare),
    (zit_symbol_id_new_file_caught_up, true, Caught),
    (zit_symbol_id_new_file_failed, true, Failed),
    (zit_symbol_id_new_file_contended, true, Contended),
    (zit_symbol_id_new_file_zero, true, Zero),
    (zit_symbol_id_new_file_bare, true, Bare),
);

#[test]
fn zit_symbol_missing_bare_name_does_not_catch_up() {
    let repo = IndexedRepo::new("xiu-symbol-missing-bare", &[("src/a.rs", ALPHA)]);
    std::fs::write(repo.root().join("src/a.rs"), "fn alpha() {}\nfn gamma() {}\n").unwrap();
    let sync = MissedFreshSync::new(Ok(0));
    let result = call(&repo, &symbol_tool(), json!({"symbol":"unfindable_symbol_xyz"}), Some(&sync));
    assert!(!result.is_error);
    assert_eq!(serde_json::from_str::<Value>(&result.content[0].text).ok(), Some(json!({
        "candidates":[], "not_found":"No symbol named \"unfindable_symbol_xyz\" in the index.",
        "indexState":index_state(&repo, 1)
    })));
    assert!(sync.roots.lock().unwrap().is_empty());
}

#[test]
fn zit_symbol_missing_name_suggests_near_name() {
    let repo = IndexedRepo::new("xiu-symbol-suggestion", &[("src/a.rs", "fn renderPage() {}\n")]);
    let answer: Value = serde_json::from_str(&text(&repo, &symbol_tool(), json!({"symbol":"render"}), None)).unwrap();
    assert_eq!(answer, json!({"candidates":[],
        "not_found":"No symbol named \"render\" in the index. Did you mean: renderPage?",
        "indexState":index_state(&repo, 1)}));
}

fn check_noncanonical_id(label: &str, absolute: bool) {
    let repo = IndexedRepo::new(label, &[("src/a.rs", ALPHA)]);
    let query = if absolute {
        format!("{}::alpha", repo.root().join("src/a.rs").display())
    } else {
        "./src/a.rs::alpha".to_string()
    };
    let sync = MissedFreshSync::new(Ok(0));
    let answer: Value = serde_json::from_str(&text(&repo, &symbol_tool(), json!({"symbol":query}), Some(&sync))).unwrap();
    assert!(sync.roots.lock().unwrap().is_empty(), "{label}");
    assert_eq!(answer.as_object().unwrap().len(), 3, "{label}");
    assert_eq!(answer["candidates"], json!([]), "{label}");
    assert_eq!(answer["indexState"], index_state(&repo, 1), "{label}");
    let message = answer["not_found"].as_str().unwrap();
    let prefix = format!("No symbol named \"{query}\" in the index.");
    let suffix = message.strip_prefix(&prefix).unwrap();
    assert!(suffix.is_empty() || (suffix.starts_with(" Did you mean: ") && suffix.ends_with('?')), "{label}: {message}");
}

#[test]
fn zit_symbol_id_dot_relative_reads_as_name() {
    check_noncanonical_id("xiu-symbol-dot-relative", false);
}

#[test]
fn zit_symbol_id_absolute_reads_as_name() {
    check_noncanonical_id("xiu-symbol-absolute", true);
}

#[test]
fn zit_symbol_id_unindexed_file() {
    let repo = IndexedRepo::new("xiu-symbol-unindexed", &[("src/a.rs", ALPHA)]);
    std::fs::write(repo.root().join("notes.xiuasset"), "asset content\n").unwrap();
    let sync = MissedFreshSync::new(Ok(0));
    let file_answer: Value = serde_json::from_str(&text(&repo, &symbols_in_tool(), json!({"file":"notes.xiuasset"}), Some(&sync))).unwrap();
    let words = file_answer["not_indexed"].as_str().unwrap();
    assert!(!words.is_empty());
    let answer: Value = serde_json::from_str(&text(&repo, &symbol_tool(), json!({"symbol":"notes.xiuasset::Foo"}), Some(&sync))).unwrap();
    assert_eq!(answer, json!({"id":"notes.xiuasset::Foo", "file":"notes.xiuasset",
        "hash":"5f30e1c6d1ef785ed8c4b312e0aaed02c29c84cf4e4a590138bcb88284c554f2", "not_indexed":words,
        "indexState":index_state(&repo, 1)}));
    assert!(sync.roots.lock().unwrap().is_empty());
}

fn check_deleted_id(label: &str, caught: bool) {
    let repo = IndexedRepo::new(label, &[("src/a.rs", ALPHA)]);
    std::fs::remove_file(repo.root().join("src/a.rs")).unwrap();
    let syncing = SyncingFreshSync::default();
    let missed = MissedFreshSync::new(Ok(0));
    let sync: &dyn ::server_core::protocol::FreshSync = if caught { &syncing } else { &missed };
    let answer: Value = serde_json::from_str(&text(&repo, &symbol_tool(), json!({"symbol":"src/a.rs::alpha"}), Some(sync))).unwrap();
    if caught {
        assert_eq!(*syncing.0.lock().unwrap(), [repo.root().to_path_buf()], "{label}");
    } else {
        assert_eq!(*missed.roots.lock().unwrap(), [repo.root().to_path_buf()], "{label}");
    }
    let expected = if caught {
        json!({"candidates":[], "not_found":"No symbol named \"src/a.rs::alpha\" in the index.",
            "indexState":index_state(&repo, 2)})
    } else {
        json!({"candidates":[], "not_found":"No symbol named \"src/a.rs::alpha\" in the index.",
            "completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"1 file differs on disk from the index: src/a.rs"}]},
            "indexState":index_state(&repo, 1), "staleFiles":["src/a.rs"]})
    };
    assert_eq!(answer, expected, "{label}");
}

#[test]
fn zit_symbol_id_deleted_caught_up() {
    check_deleted_id("xiu-symbol-deleted-caught", true);
}

#[test]
fn zit_symbol_id_deleted_past_bound() {
    check_deleted_id("xiu-symbol-deleted-missed", false);
}

#[test]
fn zit_symbol_non_utf8_raw_offsets() {
    let repo = IndexedRepo::new("xiu-symbol-invalid", &[("src/a.rs", "/* � */ fn after() {}\n")]);
    std::fs::write(repo.root().join("src/a.rs"), b"/* \xe2\x82 */ fn after() {}\n").unwrap();
    let answer: Value = serde_json::from_str(&text(&repo, &symbol_tool(), json!({"symbol":"after"}), None)).unwrap();
    assert_eq!(answer, json!({"id":"src/a.rs::after", "name":"after", "kind":"function", "file":"src/a.rs",
        "start_line":1, "end_line":1, "start_byte":9, "end_byte":22,
        "hash":"0a80e8c72018c42bbed51007da38a424f461c9ac507131d6afac1649a9fc77a2", "source":"fn after() {}",
        "indexState":index_state(&repo, 1)}));
}

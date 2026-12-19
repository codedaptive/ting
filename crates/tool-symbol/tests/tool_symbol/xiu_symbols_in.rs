// codechi:test rit
use ::server_core::protocol::{FreshSync, FreshSyncError};
use serde_json::{json, Value};

use crate::indexed_repo::IndexedRepo;
use crate::xiu_session::{call, symbols_in_tool, text, MissedFreshSync, SyncingFreshSync, ALPHA, SHIFTED, SHIFTED_HASH};
use crate::xiu_symbol::index_state;

mod zit_symbols_in_index_state {
    use super::*;

    fn check(args: Value, kind: &str, stale: bool, refusal: bool) {
        let repo = IndexedRepo::new("symbols-in-state", &[("src/a.rs", ALPHA)]);
        std::fs::write(repo.root().join("notes.xiuasset"), "asset content\n").unwrap();
        if stale {
            let path = repo.root().join("src/a.rs");
            let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
            std::fs::write(&path, "fn alphi() {}\n").unwrap();
            std::fs::OpenOptions::new().write(true).open(path).unwrap()
                .set_times(std::fs::FileTimes::new().set_modified(modified)).unwrap();
        }
        let result = call(&repo, &symbols_in_tool(), args, None);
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
        ($( $name:ident: ($args:expr, $kind:expr, $stale:expr, $refusal:expr) ),+ $(,)?) => {
            $(#[test] fn $name() { check($args, $kind, $stale, $refusal); })+
        };
    }
    rows! {
        indexed: (json!({"file":"src/a.rs"}), "symbols", false, false),
        not_indexed: (json!({"file":"notes.xiuasset"}), "not_indexed", false, false),
        no_file: (json!({"file":"src/missing.rs"}), "not_found", false, false),
        stale: (json!({"file":"src/a.rs"}), "stale", true, false),
        missing_argument: (json!({}), "", false, true),
        empty_argument: (json!({"file":""}), "", false, true),
    }
}

#[test]
fn zit_symbols_in_indexed_file() {
    let repo = IndexedRepo::new("xiu-symbols-in", &[("src/a.rs", "fn first() {}\nfn second() {}\n")]);
    let answer: Value = serde_json::from_str(&text(&repo, &symbols_in_tool(), json!({"file":"src/a.rs"}), None)).unwrap();
    assert_eq!(answer, json!({"file":"src/a.rs", "hash":"f4f98a502569539fb982e79668cdb7495e4d2e82dcd2fabb3fb1899d78f06b7e",
        "symbols":[
            {"id":"src/a.rs::first", "name":"first", "kind":"function", "start_line":1, "end_line":1, "start_byte":0, "end_byte":13},
            {"id":"src/a.rs::second", "name":"second", "kind":"function", "start_line":2, "end_line":2, "start_byte":14, "end_byte":28}
        ], "indexState":index_state(&repo, 1)}));
}

#[test]
fn zit_symbols_in_stale_caught_up() {
    let repo = IndexedRepo::new("xiu-symbols-caught-up", &[("src/a.rs", ALPHA)]);
    std::fs::write(repo.root().join("src/a.rs"), SHIFTED).unwrap();
    let sync = SyncingFreshSync::default();
    let answer: Value = serde_json::from_str(&text(&repo, &symbols_in_tool(), json!({"file":"src/a.rs"}), Some(&sync))).unwrap();
    assert_eq!(answer, json!({"file":"src/a.rs", "hash":SHIFTED_HASH, "symbols":[
        {"id":"src/a.rs::alpha", "name":"alpha", "kind":"function", "start_line":3, "end_line":3, "start_byte":2, "end_byte":15}
    ], "indexState":index_state(&repo, 2)}));
    assert_eq!(*sync.0.lock().unwrap(), [repo.root().to_path_buf()]);
}

#[test]
fn zit_symbols_in_stale_past_bound() {
    for (name, result) in [
        ("failed", Some(Err(FreshSyncError::Failed("missed".into())))),
        ("contended", Some(Err(FreshSyncError::LockContended("held".into())))),
        ("zero", Some(Ok(0))),
        ("bare", None),
    ] {
        let repo = IndexedRepo::new(name, &[("src/a.rs", ALPHA)]);
        std::fs::write(repo.root().join("src/a.rs"), SHIFTED).unwrap();
        let missed = result.map(MissedFreshSync::new);
        let answer: Value = serde_json::from_str(&text(&repo, &symbols_in_tool(), json!({"file":"src/a.rs"}),
            missed.as_ref().map(|sync| sync as &dyn FreshSync))).unwrap();
        assert_eq!(answer, json!({"file":"src/a.rs", "hash":SHIFTED_HASH, "stale":true, "symbols":[],
            "completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"1 file differs on disk from the index: src/a.rs"}]},
            "indexState":index_state(&repo, 1), "staleFiles":["src/a.rs"]}), "{name}");
        if let Some(sync) = missed { assert_eq!(*sync.roots.lock().unwrap(), [repo.root().to_path_buf()], "{name}"); }
    }
}

#[test]
fn zit_symbols_in_without_index_record() {
    let repo = IndexedRepo::new("xiu-symbols-no-record", &[("src/a.rs", ALPHA)]);
    std::fs::write(repo.root().join("src/asset.xiuasset"), "asset content\n").unwrap();
    std::fs::write(repo.root().join("src/pending.rs"), "fn pending() {}\n").unwrap();
    let sync = MissedFreshSync::new(Ok(0));
    for (name, path, expected, roots) in [
        ("not-indexed", "src/asset.xiuasset", json!({"file":"src/asset.xiuasset",
            "hash":"5f30e1c6d1ef785ed8c4b312e0aaed02c29c84cf4e4a590138bcb88284c554f2",
            "not_indexed":"Ting does not index this file: it is ignored, excluded, or not in a language Ting parses.", "symbols":[],
            "indexState":index_state(&repo, 1)}), 0),
        ("pending-source", "src/pending.rs", json!({"file":"src/pending.rs",
            "hash":"033132052b10226f8e53c5261a9e794fd19cd524cf44ae0915506a6f7796fe46", "stale":true, "symbols":[],
            "completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"1 file differs on disk from the index: src/pending.rs"}]},
            "indexState":index_state(&repo, 1), "staleFiles":["src/pending.rs"]}), 1),
    ] {
        let answer: Value = serde_json::from_str(&text(&repo, &symbols_in_tool(), json!({"file":path}), Some(&sync))).unwrap();
        assert_eq!(answer, expected, "{name}");
        assert_eq!(sync.roots.lock().unwrap().len(), roots, "{name}");
    }
    assert_eq!(*sync.roots.lock().unwrap(), [repo.root().to_path_buf()]);
}

#[test]
fn zit_symbols_in_missing_file() {
    let repo = IndexedRepo::new("xiu-symbols-missing", &[("src/a.rs", ALPHA)]);
    let result = call(&repo, &symbols_in_tool(), json!({"file":"src/missing.rs"}), None);
    assert!(!result.is_error);
    let parsed = serde_json::from_str::<Value>(&result.content[0].text);
    assert!(parsed.is_ok(), "expected JSON: {}", result.content[0].text);
    let answer = parsed.unwrap();
    assert_eq!(answer.as_object().unwrap().len(), 4);
    assert_eq!(answer["indexState"], index_state(&repo, 1));
    assert_eq!(answer["file"], "src/missing.rs");
    assert_eq!(answer["symbols"], json!([]));
    assert!(answer["not_found"].as_str().is_some_and(|message| message.contains("src/missing.rs")));
}

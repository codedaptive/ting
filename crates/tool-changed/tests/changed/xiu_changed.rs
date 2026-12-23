// codechi:test rit
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ::builder::{PathsSync, RefusalReason, RefusedPath};
use ::server_core::protocol::{FreshSync, FreshSyncError};
use ::shared::{FileRecord, Language};
use ::store::location::database_path;
use ::store::{Store, StoreBatch};
use ::tool_changed::handlers::xiu_changed::{changed_definition, handle_changed, ChangedTool};
use ::tool_support::registry::ProjectTool;
use serde_json::{json, Value};

use crate::changed_repo::IndexedRepo;

struct PathsFreshSync {
    result: Result<PathsSync, FreshSyncError>,
    asked: Mutex<Vec<Vec<String>>>,
    roots: Mutex<Vec<PathBuf>>,
}

impl FreshSync for PathsFreshSync {
    fn sync_now(&self, _root: &Path) -> Result<usize, FreshSyncError> {
        Ok(0)
    }

    fn sync_paths(&self, root: &Path, paths: &[String]) -> Result<PathsSync, FreshSyncError> {
        self.roots.lock().unwrap().push(root.to_path_buf());
        self.asked.lock().unwrap().push(paths.to_vec());
        self.result.clone()
    }
}

/// A builder that finishes an index job writing a record for `src/a.rs` with the supplied hash.
struct WritingFreshSync(&'static str);

const ALPHA: &str = "fn alpha() {}\n";

impl FreshSync for WritingFreshSync {
    fn sync_now(&self, _root: &Path) -> Result<usize, FreshSyncError> {
        Ok(0)
    }

    fn sync_paths(&self, root: &Path, _paths: &[String]) -> Result<PathsSync, FreshSyncError> {
        let record = FileRecord {
            path: "src/a.rs".into(),
            content_hash: self.0.into(),
            language: Language::Rust,
            size: ALPHA.len() as u64,
            modified_at: 1_700_000_000_000,
            indexed_at: 1_700_000_000_000,
            node_count: 0,
            errors: None,
            test_level: None,
            generated: Some(false),
        };
        let store = Store::open_writer(&database_path(root)).unwrap();
        store
            .finish_index_job(&StoreBatch { files: &[record], ..StoreBatch::default() }, &[], 1_700_000_000_000)
            .unwrap();
        store.close().unwrap();
        Ok(PathsSync { accepted: vec!["src/a.rs".into()], refused: vec![], changed: 1 })
    }
}

fn changed_tool() -> ChangedTool {
    ChangedTool {
        project: ProjectTool {
            name: "changed",
            definition: changed_definition,
            answer: handle_changed,
            worktree_notice: false,
        },
    }
}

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
                completeness == Some(&json!({"complete":false,"reasons":[{"kind":"incomplete-index","detail":format!("the index's last build or sync did not finish in {}, and a sync is finishing it", value["indexState"][0]["folder"].as_str().unwrap())}]}))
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
    let rows: [(&str, Option<&dyn FreshSync>, Expected, bool); 4] = [
        ("accepted path re-read", Some(&WritingFreshSync("960b7ddc8ead20ef925e0e6ceedba3fcc8a872cf3e7c6b354620455014dd487a")), |root| json!({
            "accepted": ["src/a.rs"], "refused": [], "changed": 1,
            "indexState": [{"folder": root, "revision": null, "writes": 2}],
        }), false),
        ("accepted path stale", Some(&WritingFreshSync("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")), |root| json!({
            "accepted": ["src/a.rs"], "refused": [], "changed": 1,
            "indexState": [{"folder": root, "revision": null, "writes": 2}],
            "staleFiles": ["src/a.rs"],
        }), true),
        ("lock contended", Some(&contended), |root| json!({
            "accepted": [], "refused": [{"path": "src/a.rs", "reason": "Another process is writing this index; ask again."}],
            "changed": 0, "indexState": [{"folder": root, "revision": null, "writes": 1}],
        }), false),
        ("no builder", None, |_| json!(
            "No builder runs for this session, so Ting cannot re-read these paths; nothing was accepted. Ask again through the server."
        ), false),
    ];
    for (name, sync, expected, stale_last) in rows {
        let repo = IndexedRepo::new(&format!("xiu-changed-state-{}", name.replace(' ', "-")), &[("src/a.rs", ALPHA)]);
        let answer = repo.call(&changed_tool(), json!({"paths": ["src/a.rs"]}), sync);
        assert!(!answer.is_error, "{name}");
        let text = &answer.content[0].text;
        let actual = serde_json::from_str(text).unwrap_or_else(|_| Value::String(text.clone()));
        assert_eq!(actual, expected(&repo.root().to_string_lossy()), "{name}");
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
        let answer = repo.call(&changed_tool(), args, None);
        assert!(answer.is_error, "{name}");
        assert!(!answer.content[0].text.contains("indexState"), "{name}: {}", answer.content[0].text);
    }
}

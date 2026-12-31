// codechi:test zut
use super::render_status_json::render_status_json;
use super::render_status_text::render_status_text;
use super::render_status_text_tests::{facts, layer};
use super::status_facts::StatusFacts;
use super::status_lineage_of_tests::moving_pin;
use super::status_part::StatusPart::{Changes, Counts, Files, IndexSync, LayerBuild, Lineage, Worktree};
use ::cli_support::{Glyphs, ASCII_GLYPHS, PLAIN_COLORS};
use ::index::{IndexState, IndexStatusFacts};
use ::repo_state::PendingChangeCounts;
use ::serde_json::{json, Value};
use ::server_core::deadline::{Clock, Deadline};
use ::shared::IndexHealth;
use ::store::StateRead;
use std::sync::{mpsc::channel, Arc, Mutex};
use std::time::{Duration, Instant};

struct FakeClock(Mutex<Instant>);

impl Clock for FakeClock {
    fn now(&self) -> Instant {
        *self.0.lock().unwrap()
    }
}

#[test]
fn collect_deferred_parts() {
    const COUNT_KEYS: &[&str] = &[
        "fileCount", "nodeCount", "edgeCount", "nodesByKind", "languages", "filesByLanguage",
        "parsedFilesByLanguage", "unparsedLanguages", "pendingRefs",
    ];
    const FILE_KEYS: &[&str] = &[
        "reindexRecommended", "frameworksChangedSinceIndex", "filesNeedingReindex", "filesWithParseErrors",
    ];
    let clock = Arc::new(FakeClock(Mutex::new(Instant::now())));
    let deadline = Deadline::after(clock.clone(), Duration::from_millis(250));
    *clock.0.lock().unwrap() += Duration::from_millis(300);
    let glyphs = Glyphs { colors: PLAIN_COLORS, ..ASCII_GLYPHS };
    #[derive(Debug)]
    enum ChangeRead {
        Whole,
        SparseUnread,
        Unsettled,
    }
    use ChangeRead::{SparseUnread, Unsettled, Whole};
    for (held, changes, builder, late, counts, errors, added, names, keys, current, busy) in [
        (vec![], Whole, vec![], vec![], (9, 10, 11), 1, 0, None, None, true, None),
        (vec![Counts], Whole, vec![], vec![Counts], (2, 3, 4), 1, 0,
            Some("counts"), Some(json!(COUNT_KEYS)), false, None),
        (vec![Files], Whole, vec![], vec![Files], (9, 10, 11), 0, 0,
            Some("file health"), Some(json!(FILE_KEYS)), true, None),
        (vec![Changes], Whole, vec![], vec![Changes], (9, 10, 11), 1, 1,
            Some("changes on disk"), Some(json!(["pendingChanges"])), false, None),
        (vec![Counts, Files, Changes], Whole, vec![], vec![Counts, Files, Changes], (2, 3, 4), 0, 1,
            Some("counts, file health, changes on disk"),
            Some(json!([COUNT_KEYS, FILE_KEYS, &["pendingChanges"]].concat())), false, None),
        (vec![Worktree], Whole, vec![], vec![Worktree], (9, 10, 11), 1, 0,
            Some("worktree check"), Some(json!(["worktreeMismatch"])), true, None),
        (vec![Lineage], Whole, vec![], vec![Lineage], (9, 10, 11), 1, 0,
            Some("lineage"), Some(json!(["lineage"])), true, None),
        (vec![], SparseUnread, vec![], vec![Changes], (9, 10, 11), 1, 0,
            Some("changes on disk"), Some(json!(["pendingChanges"])), false, None),
        (vec![], Unsettled, vec![], vec![Changes], (9, 10, 11), 1, 0,
            Some("changes on disk"), Some(json!(["pendingChanges"])), false, None),
        (vec![], Whole, vec!["layerBuild", "indexSync"], vec![LayerBuild, IndexSync], (9, 10, 11), 1, 0,
            Some("layer build, index sync"), Some(json!(["layerBuild", "indexSync"])), true, None),
        (vec![], Whole, vec![], vec![Counts], (2, 3, 4), 1, 0,
            Some("counts"), Some(json!(COUNT_KEYS)), false, Some(Counts)),
        (vec![], Whole, vec![], vec![Files], (9, 10, 11), 0, 0,
            Some("file health"), Some(json!(FILE_KEYS)), true, Some(Files)),
        (vec![], Whole, vec![], vec![Changes], (9, 10, 11), 1, 1,
            Some("changes on disk"), Some(json!(["pendingChanges"])), false, Some(Changes)),
    ] {
        let case = format!("held={held:?}, changes={changes:?}, builder={builder:?}, busy={busy:?}");
        let mut status = facts();
        status.index_state = Some(IndexState::Complete);
        status.built_with_version = Some("1.6.2".into());
        status.built_with_extraction_version = Some(28);
        if matches!(changes, Whole) {
            status.changes.added = 1;
        }
        let (worktree_tx, worktree_rx) = channel();
        if !held.contains(&Worktree) {
            worktree_tx.send(None).unwrap();
        }
        let (count_tx, count_rx) = channel();
        let (file_tx, file_rx) = channel();
        let (change_tx, change_rx) = channel();
        if !held.contains(&Counts) {
            count_tx.send(Ok(if busy == Some(Counts) { None } else { Some(StateRead::Read {
                value: StatusFacts { files: 9, nodes: 10, edges: 11, ..status.clone() },
                states: vec![],
            }) })).unwrap();
        }
        if !held.contains(&Files) {
            file_tx.send(Ok(if busy == Some(Files) { None } else { Some(StateRead::Read {
                value: IndexStatusFacts {
                    state: Some(IndexState::Complete),
                    built_with_version: Some("1.6.2".into()),
                    built_with_extraction_version: Some(28),
                    stale: false,
                    reindex_recommended: false,
                    frameworks_changed: None,
                    health: IndexHealth { needs_reindex: vec![], parse_errors: vec!["a.rs".into()] },
                },
                states: vec![],
            }) })).unwrap();
        }
        if !held.contains(&Changes) {
            let value = match changes {
                Whole => StateRead::Read { value: Some(PendingChangeCounts::default()), states: vec![] },
                SparseUnread => StateRead::Read { value: None, states: vec![] },
                Unsettled => StateRead::Unsettled { states: vec![] },
            };
            change_tx.send(Ok(if busy == Some(Changes) { None } else { Some(value) })).unwrap();
        }
        let (lineage_tx, lineage_rx) = channel();
        if !held.contains(&Lineage) {
            lineage_tx.send(moving_pin()).unwrap();
        }
        super::collect_deferred_parts::collect_deferred_parts(
            &deadline, &mut status, count_rx, file_rx, change_rx, worktree_rx, Some(lineage_rx), &builder,
        ).unwrap();
        assert_eq!(status.not_read_in_time, late, "{case}");
        if held.contains(&Lineage) {
            assert_eq!(status.lineage, None, "{case}");
        } else {
            assert_eq!(status.lineage, Some(moving_pin()), "{case}");
        }
        assert_eq!((status.files, status.nodes, status.edges), counts, "{case}");
        assert_eq!(status.health.parse_errors.len(), errors, "{case}");
        assert_eq!(status.changes.added, added, "{case}");
        if matches!(changes, SparseUnread) {
            assert_eq!(status.changes, PendingChangeCounts::default(), "{case}");
        }
        assert_eq!(status.project_path, std::path::Path::new("/repo"), "{case}");
        assert_eq!(status.built_with_version.as_deref(), Some("1.6.2"), "{case}");
        assert_eq!(status.built_with_extraction_version, Some(28), "{case}");
        assert_eq!(status.index_state, Some(IndexState::Complete), "{case}");
        assert_eq!(status.layer_states, vec![layer("/repo/.ccting/ccting.db", Some("abc"), 4)], "{case}");

        let mut out = Vec::new();
        render_status_text(&status, false, &glyphs, &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        let warnings: Vec<_> = text.lines().filter_map(|line| line.split_once("Not read in time: ").map(|(_, s)| s)).collect();
        assert_eq!(warnings, names.as_slice(), "{case}");
        assert_eq!(text.contains("Index is up to date"), current, "{case}");
        let json: Value = serde_json::from_str(&render_status_json(&status)).unwrap();
        assert_eq!(json.get("worktreeMismatch").is_none(), held.contains(&Worktree), "{case}");
        assert_eq!(json["projectPath"], "/repo", "{case}");
        assert_eq!(json["index"]["state"], "complete", "{case}");
        assert_eq!(json["index"]["builtWithVersion"], "1.6.2", "{case}");
        assert_eq!(json["index"]["builtWithExtractionVersion"], 28, "{case}");
        assert_eq!(json.get("notReadInTime"), keys.as_ref(), "{case}");
    }
}

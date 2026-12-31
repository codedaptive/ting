use super::render_unread_index::render_unread_index;
use cli_support::{Glyphs, ASCII_GLYPHS, PLAIN_COLORS};
use serde_json::{json, Value};
use super::status_facts::StatusFacts;
use super::status_part::StatusPart::{Changes, Counts, Files, IndexSync, LayerBuild, Store, Worktree};
use server_core::projects::StatusLineageRead;

#[test]
fn status_deadline_unread_index() {
    let glyphs = Glyphs { colors: PLAIN_COLORS, ..ASCII_GLYPHS };
    let status = StatusFacts {
        project_path: "/repo".into(),
        index_path: "/repo/.data".into(),
        lineage: Some(StatusLineageRead::NotRead),
        not_read_in_time: vec![Counts, Files, Changes, Store, Worktree, LayerBuild, IndexSync],
        ..Default::default()
    };
    for json in [false, true] {
        let mut out = Vec::new();
        render_unread_index(&status, None, None, json, &glyphs, &mut out).unwrap();
        if json {
            assert_eq!(serde_json::from_slice::<Value>(&out).unwrap(), json!({
                "initialized": true, "version": env!("CARGO_PKG_VERSION"),
                "projectPath": "/repo", "indexPath": "/repo/.data", "lineage": null,
                "index": {"builtWithVersion": null, "builtWithExtractionVersion": null,
                    "currentExtractionVersion": ::extract_base::EXTRACTION_VERSION, "state": null,
                    "storeFormat": null, "currentStoreFormat": 15},
                "notReadInTime": ["fileCount", "nodeCount", "edgeCount", "nodesByKind",
                    "languages", "filesByLanguage", "parsedFilesByLanguage", "unparsedLanguages", "pendingRefs",
                    "reindexRecommended", "frameworksChangedSinceIndex", "filesNeedingReindex", "filesWithParseErrors",
                    "pendingChanges", "lastIndexed", "dbSizeBytes", "walSizeBytes", "backend", "journalMode",
                    "rebuildInProgress", "worktreeMismatch", "layerBuild", "indexSync"]
            }));
        } else {
            assert_eq!(String::from_utf8(out).unwrap(), concat!(
                "\nTing Status\n\nProject: /repo\n",
                "Index:   unknown, built with unknown (extraction unknown)\n",
                "Format:  unknown\n",
                "**Lineage:** not read (no registry, another format, or busy)\n",
                "Not read in time: counts, file health, changes on disk, index file, worktree check, layer build, index sync\n"
            ));
        }
    }
    for (state, version, extraction, expected_state, expected_text) in [
        (Some(::index::IndexState::Complete), Some("1.1.3"), Some(12), Some("complete"),
            "Index:   complete, built with 1.1.3 (extraction 12)"),
        (None, Some("1.1.3"), Some(12), None, "Index:   unknown, built with 1.1.3 (extraction 12)"),
        (None, None, None, None, "Index:   unknown, built with unknown (extraction unknown)"),
    ] {
        let facts = ::index::IndexBuildFacts {
            state, built_with_version: version.map(str::to_owned), built_with_extraction_version: extraction, stale: false,
        };
        for json in [false, true] {
            let mut out = Vec::new();
            render_unread_index(&status, Some(&facts), None, json, &glyphs, &mut out).unwrap();
            if json {
                let mut expected = json!({
                    "initialized": true, "version": env!("CARGO_PKG_VERSION"),
                    "projectPath": "/repo", "indexPath": "/repo/.data", "lineage": null,
                    "index": {"builtWithVersion": version, "builtWithExtractionVersion": extraction,
                        "currentExtractionVersion": ::extract_base::EXTRACTION_VERSION, "state": expected_state,
                        "storeFormat": null, "currentStoreFormat": 15},
                    "notReadInTime": ["fileCount", "nodeCount", "edgeCount", "nodesByKind",
                        "languages", "filesByLanguage", "parsedFilesByLanguage", "unparsedLanguages", "pendingRefs",
                        "reindexRecommended", "frameworksChangedSinceIndex", "filesNeedingReindex", "filesWithParseErrors",
                        "pendingChanges", "lastIndexed", "dbSizeBytes", "walSizeBytes", "backend", "journalMode",
                        "rebuildInProgress", "worktreeMismatch"]
                });
                let late = expected["notReadInTime"].as_array_mut().unwrap();
                late.extend([json!("layerBuild"), json!("indexSync")]);
                assert_eq!(serde_json::from_slice::<Value>(&out).unwrap(), expected);
            } else {
                assert_eq!(String::from_utf8(out).unwrap(), format!(
                    "\nTing Status\n\nProject: /repo\n{expected_text}\nFormat:  unknown\n**Lineage:** not read (no registry, another format, or busy)\nNot read in time: counts, file health, changes on disk, index file, worktree check, layer build, index sync\n"
                ));
            }
        }
    }
}

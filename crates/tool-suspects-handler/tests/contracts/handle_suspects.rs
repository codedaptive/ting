use crate::fixtures::{edge, node};
use ::server_core::protocol::ToolResult;
use ::shared::test_support::TempDir;
use ::store::location::database_path;
use ::store::{Store, StoreBatch};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Value};
use tool_suspects_handler::handlers::suspects::handle_suspects;

// Every test opens a real Store on disk: integration.
mod integration {
    use super::*;

    fn answer(root: &TempDir, args: Value) -> ToolResult {
        let project = IndexedProject::open(&root.path).unwrap();
        handle_suspects(&project, args.as_object().unwrap(), None)
    }

    fn empty_project(tag: &str) -> TempDir {
        let root = TempDir::new(tag);
        Store::open_writer(&database_path(&root.path)).unwrap().close().unwrap();
        root
    }

    #[test]
    fn rit_empty_project_answers_no_suspects() {
        let root = empty_project("suspects-empty-text");
        let result = answer(&root, json!({}));
        assert_eq!(
            result.content[0].text,
            "No suspect call edges.\n\n\
            May be missing edges: the index's last build or sync did not finish\nIndex: no revision write 0"
        );
        assert!(!result.is_error);
    }

    #[test]
    fn limit_zero_is_success_guidance() {
        let root = empty_project("suspects-limit-zero");
        let result = answer(&root, json!({"limit": 0}));
        assert_eq!(result.content[0].text, "✗ limit must be a positive integer or \"all\".");
        assert!(!result.is_error);
    }

    #[test]
    fn rit_empty_project_json_lists_no_suspects() {
        let root = empty_project("suspects-empty-json");
        let result = answer(&root, json!({"format": "json"}));
        let folder = serde_json::to_string(&root.path).unwrap();
        assert_eq!(
            result.content[0].text,
            format!(
                "{{\n  \"version\": 1,\n  \"suspects\": [],\n  \"completeness\": {{\n    \"complete\": false,\n    \"reasons\": [\n      {{\n        \"kind\": \"incomplete-index\",\n        \"detail\": \"the index's last build or sync did not finish\"\n      }}\n    ]\n  }},\n  \"indexState\": [\n    {{\n      \"folder\": {folder},\n      \"revision\": null,\n      \"writes\": 0\n    }}\n  ]\n}}"
            )
        );
        assert!(!result.is_error);
    }

    #[test]
    fn rit_one_fuzzy_low_confidence_edge_is_one_suspect() {
        let root = TempDir::new("suspects-one-edge");
        let store = Store::open_writer(&database_path(&root.path)).unwrap();
        let nodes = [
            node("caller", "run", "function", "typescript", "src/a.ts", 2),
            node("target", "computeTotal", "function", "typescript", "src/b.ts", 3),
        ];
        let edges = [edge(
            "caller",
            "target",
            json!({"resolvedBy": "fuzzy", "confidence": 0.5, "refName": "computeTotal"}),
            7,
        )];
        store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                edges: &edges,
                ..StoreBatch::default()
            })
            .unwrap();
        store.close().unwrap();
        let result = answer(&root, json!({}));
        assert_eq!(
            result.content[0].text,
            "1 suspect targets (1 call edges)\n\
            1. [score 1] Q::computeTotal  src/b.ts:3  1 call(s)  low-confidence  defs=1\n    \
            run  src/a.ts:7  computeTotal  fuzzy 0.5\n\n\
            May be missing edges: the index's last build or sync did not finish\nIndex: no revision write 0"
        );
        assert!(!result.is_error);
    }
}

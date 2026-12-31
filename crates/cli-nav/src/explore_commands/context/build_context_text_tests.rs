// codechi:test rit
//! The context composition over a real index: the tools lane's retrieval, builder and formatters run for real.

mod integration {
    use super::super::build_context_text::build_context_text;
    use ::index::{index_repo, IndexOptions};
    use ::search::search::corpus::SearchWriter;
    use ::shared::test_support::TempDir;
    use ::store::{location::database_path, Store};
    use ::tool_support::project::IndexedProject;
    use serde_json::Value;

    fn indexed(label: &str) -> TempDir {
        let dir = TempDir::new(label);
        std::fs::create_dir(dir.path.join("src")).unwrap();
        std::fs::write(dir.path.join("src/auth.ts"), concat!(
            "export function parseToken(t: string){ return parseTokenExpiry(t) + t.trim().length; }\n",
            "export function parseTokenExpiry(t: string){ return Date.parse(t); }\n",
        )).unwrap();
        let db = database_path(&dir.path);
        let store = Store::open_writer(&db).unwrap();
        let mut sidecar = SearchWriter::open(&db).unwrap();
        let options = IndexOptions { threads: 1, files: Some(&::source_files::DiskFileSource), ..IndexOptions::default() };
        assert!(index_repo(&dir.path, &store, &options, &mut sidecar, &mut |_| {}, None).unwrap().success);
        store.close().unwrap();
        dir
    }

    /// The paths of `used`, the records of the files the answer names.
    fn paths(used: &[::shared::FileRecord]) -> Vec<&str> {
        used.iter().map(|record| record.path.as_str()).collect()
    }

    fn json(project: &IndexedProject, max_nodes: Option<usize>, include_code: bool) -> Value {
        let (text, used) = build_context_text(project, "parseToken parseTokenExpiry", max_nodes, include_code, true).unwrap();
        assert_eq!(paths(&used), ["src/auth.ts"]);
        serde_json::from_str(&text).unwrap()
    }

    #[test]
    fn rit_json_carries_the_task_nodes_and_code_blocks() {
        let dir = indexed("context-text-json");
        let project = IndexedProject::open(&dir.path).unwrap();
        let value = json(&project, None, true);
        assert_eq!(value["query"], "parseToken parseTokenExpiry");
        let names: Vec<&str> = value["nodes"].as_array().unwrap().iter().filter_map(|n| n["name"].as_str()).collect();
        assert!(names.contains(&"parseToken") && names.contains(&"parseTokenExpiry"), "{names:?}");
        assert!(!value["codeBlocks"].as_array().unwrap().is_empty());
        project.close().unwrap();
    }

    #[test]
    fn rit_without_code_the_blocks_are_empty_and_the_nodes_stay() {
        let dir = indexed("context-text-no-code");
        let project = IndexedProject::open(&dir.path).unwrap();
        let value = json(&project, None, false);
        assert_eq!(value["codeBlocks"], serde_json::json!([]));
        assert!(!value["nodes"].as_array().unwrap().is_empty());
        project.close().unwrap();
    }

    #[test]
    fn rit_max_nodes_bounds_the_nodes() {
        let dir = indexed("context-text-max-nodes");
        let project = IndexedProject::open(&dir.path).unwrap();
        assert_eq!(json(&project, Some(1), true)["nodes"].as_array().unwrap().len(), 1);
        project.close().unwrap();
    }

    #[test]
    fn rit_markdown_has_the_heading_query_and_both_symbols_without_the_note() {
        let dir = indexed("context-text-markdown");
        let project = IndexedProject::open(&dir.path).unwrap();
        let (text, used) = build_context_text(&project, "parseToken parseTokenExpiry", None, true, false).unwrap();
        assert_eq!(paths(&used), ["src/auth.ts"]);
        assert!(text.starts_with("## Code Context\n"), "{text}");
        assert!(text.contains("**Query:** parseToken parseTokenExpiry"), "{text}");
        assert!(text.contains("- **parseToken** (function) - src/auth.ts:1"), "{text}");
        assert!(text.contains("- **parseTokenExpiry** (function) - src/auth.ts:2"), "{text}");
        assert!(!text.contains("Low-confidence"), "{text}");
        project.close().unwrap();
    }

    #[test]
    fn rit_markdown_ends_with_the_low_confidence_note_on_common_words() {
        let dir = indexed("context-text-low");
        let project = IndexedProject::open(&dir.path).unwrap();
        let (text, _) = build_context_text(&project, "expiry banana", None, true, false).unwrap();
        assert!(text.contains("\n\n### ⚠️ Low-confidence match\n\n"), "{text}");
        assert!(text.ends_with("Do not assume the list above is comprehensive."), "{text}");
        project.close().unwrap();
    }
}

// codechi:test rit
// A real indexed project and its files on disk: integration.
mod integration {
    use super::super::search_project;
    use crate::orphans::{SearchHits, TextHit};
    use ::shared::test_support::TempDir;
    use ::shared::{FileRecord, Language};
    use ::store::location::database_path;
    use ::store::{Store, StoreBatch};
    use ::tool_support::project::IndexedProject;

    fn record(path: &str) -> FileRecord {
        FileRecord { path: path.into(), content_hash: format!("h-{path}"), language: Language::Rust, size: 100, modified_at: 1_000, indexed_at: 1_000, node_count: 0, errors: None, test_level: None, generated: Some(false), reads_env: None }
    }

    /// A project indexing `a.rs` (two hits), `b.rs` (one hit) and `gone.rs` (indexed, not on disk); `other.rs` is
    /// on disk with a hit but not indexed.
    fn project(label: &str) -> (TempDir, IndexedProject) {
        let dir = TempDir::new(label);
        let writer = Store::open_writer(&database_path(&dir.path)).unwrap();
        let files = [record("a.rs"), record("b.rs"), record("gone.rs")];
        writer.write_batch(&StoreBatch { nodes: &[], edges: &[], references: &[], files: &files }).unwrap();
        writer.close().unwrap();
        std::fs::write(dir.join("a.rs"), "let needle = 1;\nneedle();\n").unwrap();
        std::fs::write(dir.join("b.rs"), "// needle\n").unwrap();
        std::fs::write(dir.join("other.rs"), "needle\n").unwrap();
        let project = IndexedProject::open(&dir.path).unwrap();
        (dir, project)
    }

    #[test]
    fn zit_hits_over_the_indexed_files_with_the_unread_count() {
        let (_dir, project) = project("orphans-search-hits");
        let mut got = search_project(&project, "needle", 10).unwrap();
        got.hits.sort_by(|a, b| (&a.path, a.line).cmp(&(&b.path, b.line)));
        assert_eq!(got, SearchHits {
            hits: vec![
                TextHit { path: "a.rs".into(), line: 1, text: "let needle = 1;".into() },
                TextHit { path: "a.rs".into(), line: 2, text: "needle();".into() },
                TextHit { path: "b.rs".into(), line: 1, text: "// needle".into() },
            ],
            truncated: false,
            unread: 1,
        });
    }

    #[test]
    fn zit_hits_past_the_cap_mark_the_search_truncated() {
        let (_dir, project) = project("orphans-search-cap");
        let got = search_project(&project, "needle", 2).unwrap();
        assert_eq!((got.hits.len(), got.truncated, got.unread), (2, true, 1));
    }

    #[test]
    fn a_pattern_that_cannot_compile_is_greps_message() {
        let (_dir, project) = project("orphans-search-pattern");
        assert_eq!(search_project(&project, "(", 10), Err("Invalid regular expression: /(/: Unterminated group".into()));
    }
}

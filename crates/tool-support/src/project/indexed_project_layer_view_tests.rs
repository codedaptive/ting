// codechi:test zit
use ::search::search::rank::SearchResult;
use ::shared::{Language, Node, NodeKind};
use ::store::location::database_path;

use super::test_project::{file_record, node, TestProject};
use super::IndexedProject;

mod integration {
    use super::*;

    type Search = fn(&IndexedProject) -> Result<Vec<SearchResult>, String>;

    fn named(id: &str, name: &str) -> Node {
        Node {
            name: name.into(),
            qualified_name: name.into(),
            ..node(id, NodeKind::Function, "src/a.rs", Language::Rust)
        }
    }

    #[test]
    fn zit_a_totals_read_error_takes_the_text_search_failure_path() {
        let rows = [named("a", "alphaOne"), named("b", "beta")];
        let files = [file_record("src/a.rs", Language::Rust, 2)];
        let project = TestProject::with_rows("layer-view-totals-error", &rows, &[], &files, true);
        rusqlite::Connection::open(database_path(project.root()))
            .unwrap()
            .execute("UPDATE search_lengths SET length = 'not a number'", [])
            .unwrap();
        let cases: [(&str, Search, Result<Vec<String>, String>); 2] = [
            ("search_nodes", |p| p.search_nodes("alphaOne", &[], 10), Ok(vec!["a".to_string()])),
            (
                "context_search_nodes",
                |p| p.context_search_nodes("alphaOne", &[], 10),
                Err("context search: full-text search failed for \"alphaOne\"".to_string()),
            ),
        ];
        for (label, search, expected) in cases {
            let found = search(&project.open()).map(|hits| hits.into_iter().map(|hit| hit.node.id).collect());
            assert_eq!(found, expected, "{label}");
        }
    }
}

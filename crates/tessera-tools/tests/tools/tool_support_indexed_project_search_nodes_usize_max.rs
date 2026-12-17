//! `IndexedProject::search_nodes` with `limit: usize::MAX` and an unreadable sidecar: LIKE answers with the limit
//! as it is, uncut (the usize path never multiplies a limit for a source that does not run).

use search_api::SearchRead;
use ::search_sidecar::search_sidecar_path;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::store_location::DATABASE_FILENAME;
use graph_data::DEFAULT_INDEX_DIR;

use ::tool_support_project::test_project::{file_record, node, TestProject};

fn named(id: &str, kind: NodeKind, name: &str) -> Node {
    Node {
        name: name.into(),
        qualified_name: name.into(),
        ..node(id, kind, "src/a.rs", Language::Rust)
    }
}

fn rit_a_like_answered_query_with_the_largest_limit_returns_every_like_hit() {
    let rows = [
        named("a", NodeKind::Function, "signInWithGoogle"),
        named("b", NodeKind::Method, "signIn"),
        named("c", NodeKind::Function, "render"),
    ];
    let files = [file_record("src/a.rs", Language::Rust, 3)];
    let project = TestProject::with_rows("search-nodes-usize-max", &rows, &[], &files, false);
    let db = project.root().join(DEFAULT_INDEX_DIR).join(DATABASE_FILENAME);
    std::fs::write(search_sidecar_path(&db), b"not sqlite").unwrap();
    let hits = project.open().search_nodes("signIn", &[], usize::MAX).unwrap();
    let ids: Vec<String> = hits.into_iter().map(|hit| hit.node.id).collect();
    // LIKE: b exact, a by prefix; rescored b (+80) then a (+21).
    assert_eq!(ids, ["b", "a"]);
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_a_like_answered_query_with_the_largest_limit_returns_every_like_hit,
    );
}

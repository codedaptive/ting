// codechi:test rit
//! `IndexedProject::search_nodes_limited`: the one body behind `search_nodes` (a count) and `search_nodes_js_limit`
//! (a JS number).

use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::search::search::rank::SearchLimit;

use super::test_project::{file_record, node, TestProject};

fn named(id: &str, kind: NodeKind, name: &str) -> Node {
    Node {
        name: name.into(),
        qualified_name: name.into(),
        ..node(id, kind, "src/a.rs", Language::Rust)
    }
}

fn project() -> TestProject {
    let rows = [
        named("a", NodeKind::Function, "signInWithGoogle"),
        named("b", NodeKind::Method, "signIn"),
        named("c", NodeKind::Function, "render"),
    ];
    let files = [file_record("src/a.rs", Language::Rust, 3)];
    TestProject::with_rows("search-nodes-limited", &rows, &[], &files, true)
}

fn ids(project: &TestProject, query: &str, kinds: &[NodeKind], limit: SearchLimit) -> Result<Vec<String>, String> {
    project
        .open()
        .search_nodes_limited(query, kinds, false, limit)
        .map(|hits| hits.into_iter().map(|hit| hit.node.id).collect())
}

#[test]
fn rit_a_count_answers_as_search_nodes() {
    let project = project();
    let opened = project.open();
    for (query, kinds) in [("signIn", &[][..]), ("signIn", &[NodeKind::Function][..]), ("kind:function", &[][..]), ("", &[][..])] {
        for n in [0, 1, 2, 10] {
            let today: Vec<String> = opened
                .search_nodes(query, kinds, n)
                .unwrap()
                .into_iter()
                .map(|hit| hit.node.id)
                .collect();
            assert_eq!(ids(&project, query, kinds, SearchLimit::Count(n)), Ok(today), "{query:?}, n {n}");
        }
    }
}

#[test]
fn rit_a_js_limit_gives_the_fork_answer() {
    let project = project();
    assert_eq!(
        ids(&project, "signIn", &[], SearchLimit::Js(f64::NAN)),
        Err("datatype mismatch".to_string())
    );
    assert_eq!(ids(&project, "signIn", &[], SearchLimit::Js(-1.0)), Ok(vec!["b".to_string()]));
}

// codechi:test rit
use super::context_retrieval_fixture::context_retrieval_fixture;
use super::*;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::tool_support::project::test_project::node;
use ::tool_support::project::test_project::TestProject;
use ::search::search::rank::SearchResult;
#[test]
fn rit_common_single_word_noise_loses_to_two_term_corroboration() {
    let d = context_retrieval_fixture("ctx-rerank");
    let exact = vec![SearchResult {
        node: node("FLAT", NodeKind::Constant, "src/noise.rs", Language::Rust),
        score: 21.0,
    }];
    let text = vec![SearchResult {
        node: node(
            "FlatObject",
            NodeKind::Class,
            "src/model.rs",
            Language::Rust,
        ),
        score: 20.0,
    }];
    let ranked = context_rerank(
        &d.open(),
        "flat object",
        &["flat".into(), "object".into()],
        &exact,
        text,
    )
    .unwrap();
    assert_eq!(ranked[0].node.name, "FlatObject");
}

fn dominant_project(label: &str, path: &str, core_edges: usize, other_edges: usize) -> TestProject {
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    for (file, count) in [(path, core_edges), ("extensions/other.rs", other_edges)] {
        for i in 0..=count {
            let id = format!("{file}-{i}");
            nodes.push(node(&id, NodeKind::Function, file, Language::Rust));
            if i > 0 {
                edges.push(Edge {
                    source: format!("{file}-{}", i - 1),
                    target: id,
                    kind: EdgeKind::Calls,
                    metadata: None,
                    line: None,
                    column: None,
                    provenance: None,
                });
            }
        }
    }
    TestProject::with_rows(label, &nodes, &edges, &[], false)
}

fn hit(path: &str) -> SearchResult {
    SearchResult {
        node: node(path, NodeKind::Function, path, Language::Rust),
        score: 10.0,
    }
}

#[test]
fn rit_a_three_to_one_core_boosts_only_its_directory_not_a_similar_prefix() {
    let dir = dominant_project("ctx-core-directory", "lib/core/base.rs", 21, 7);
    let ranked = context_rerank(
        &dir.open(),
        "core",
        &[],
        &[],
        vec![hit("lib/core/sibling.rs"), hit("lib/core_extra/other.rs")],
    )
    .unwrap();
    assert_eq!(ranked[0].node.file_path, "lib/core/sibling.rs");
    assert_eq!(ranked[0].score, 35.0);
    assert_eq!(ranked[1].score, 10.0);
}

#[test]
fn rit_a_core_below_three_times_the_runner_up_does_not_boost() {
    let dir = dominant_project("ctx-core-ratio", "lib/core/base.rs", 20, 7);
    let ranked = context_rerank(
        &dir.open(),
        "core",
        &[],
        &[],
        vec![hit("lib/core/sibling.rs")],
    )
    .unwrap();
    assert_eq!(ranked[0].score, 10.0);
}

#[test]
fn rit_a_root_level_dominant_file_has_no_directory_to_boost() {
    for path in ["base.rs", "/base.rs"] {
        let dir = dominant_project("ctx-core-root", path, 21, 7);
        let ranked =
            context_rerank(&dir.open(), "core", &[], &[], vec![hit("/sibling.rs")]).unwrap();
        assert_eq!(ranked[0].score, 10.0, "{path}");
    }
}

#[test]
fn rit_a_dominant_file_read_error_is_not_an_unboosted_success() {
    let dir = context_retrieval_fixture("ctx-core-error");
    let project = dir.open();
    let connection =
        rusqlite::Connection::open(::store::location::database_path(dir.root())).unwrap();
    connection.execute("DROP TABLE edges", []).unwrap();
    assert!(context_rerank(&project, "core", &[], &[], vec![hit("lib/core.rs")]).is_err());
}

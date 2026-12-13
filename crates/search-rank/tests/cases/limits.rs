//! Public number coercion and the distinction between rejected limits and a lost reader.
use crate::fixture::{node, RankIndex};
use search_catalog::NodeCatalog;
use search_rank::{search_nodes_js_limit, SearchOptions};

fn run(index: &mut RankIndex, query: &str, limit: f64) -> Result<Vec<String>, String> {
    let options = SearchOptions {
        limit: 1,
        ..Default::default()
    };
    search_nodes_js_limit(
        &index.store,
        &mut NodeCatalog::default(),
        &mut index.reader,
        query,
        &options,
        limit,
    )
    .map(|hits| hits.into_iter().map(|r| r.node.id).collect())
}

#[test]
fn only_unfiltered_sql_pages_reject_noninteger_limits() {
    let nodes = [node("a", "alpha", "src/a"), node("b", "alphabet", "src/b")];
    let mut index = RankIndex::new("js-pages", &nodes, false);
    for q in ["kind:function", "alpha"] {
        assert_eq!(run(&mut index, q, 2.5).unwrap_err(), "datatype mismatch");
        assert_eq!(
            run(&mut index, &format!("{q} path:src"), 2.5).unwrap(),
            ["a", "b"]
        );
    }
    assert!(run(&mut index, "absent", f64::NAN).unwrap().is_empty());
}

#[test]
fn a_rejected_fts_limit_leaves_the_reader_usable() {
    let nodes = [node("a", "alpha", "a.rs"), node("b", "alphabet", "b.rs")];
    let mut index = RankIndex::new("js-fts", &nodes, true);
    assert_eq!(
        run(&mut index, "alpha", f64::NAN).unwrap_err(),
        "datatype mismatch"
    );
    assert!(index.reader.is_some());
    assert_eq!(run(&mut index, "alpha", 2.0).unwrap(), ["a", "b"]);
}

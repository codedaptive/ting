//! The time of `search_nodes` over 20,000 nodes, cold (a new catalog and a new sidecar reader) and warm.
//! Use the `measurements` feature for this release measurement.

use std::time::Instant;

use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::search_reader::SearchReader;
use ::search_catalog::NodeCatalog;
use ::search_rank::SearchOptions;

use crate::search_index::{sym, SearchIndex};

/// 20,000 functions in 200 files, a docstring on every third, names `handle<i % 97>Event<i>`.
fn nodes() -> Vec<Node> {
    (0..20_000)
        .map(|i| {
            let name = format!("handle{}Event{i}", i % 97);
            let file = format!("src/m{}/f{}.ts", i / 100 % 13, i / 100);
            let mut n = sym(
                &format!("function:{i:032x}"),
                NodeKind::Function,
                &name,
                &name,
                &file,
            );
            if i % 3 == 0 {
                n.docstring = Some(format!(
                    "Handles event {i} for the module and returns its result"
                ));
            }
            n
        })
        .collect()
}

#[test]
fn rit_search_nodes_at_twenty_thousand_nodes() {
    let mut index = SearchIndex::new("rank-timing", &nodes(), true);
    let options = SearchOptions::default();
    // Each source in turn: a rare FTS prefix, a common one (6,667 docstring hits), LIKE (a camelCase part FTS
    // cannot see), fuzzy (a typo), filter-only.
    for query in [
        "handle42Event4",
        "handles",
        "Event19999",
        "handle42Evnt42",
        "kind:function",
    ] {
        index.catalog = NodeCatalog::default();
        let started = Instant::now();
        index.reader = SearchReader::open(&index.db()).unwrap();
        let hits = index.search(query, &options).len();
        let cold = started.elapsed();
        let started = Instant::now();
        index.search(query, &options);
        let warm = started.elapsed();
        println!(
            "{query:>16}: {hits:>3} hits, cold {:.1} ms (catalog load, reader open), warm {:.1} ms",
            cold.as_secs_f64() * 1e3,
            warm.as_secs_f64() * 1e3
        );
    }
}

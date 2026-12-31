// codechi:test zit
//! `InMemoryGraph`'s reads return the fork's SQL orders.

use ::shared::EdgeKind as E;
use ::shared::Language;
use ::shared::NodeKind as K;
use crate::graph::reader::GraphReader;
use crate::graph::reader::InMemoryGraph;
use crate::graph::test_support::edge;
use crate::graph::test_support::file;
use crate::graph::test_support::graph_fixture;
use crate::graph::test_support::node;
use crate::graph::test_support::t_node;

fn ids<T>(items: &[T], f: impl Fn(&T) -> String) -> Vec<String> {
    items.iter().map(f).collect()
}

#[test]
fn outgoing_edges_sort_by_kind_text_then_target_line_column() {
    // `references` < `type_of` by text, though TypeOf is declared later; a missing line sorts first.
    let g = InMemoryGraph::new(
        vec![
            t_node("A", K::Function),
            t_node("B", K::Function),
            t_node("C", K::Function),
        ],
        vec![
            edge("A", "C", E::TypeOf, Some(1)),
            edge("A", "C", E::Calls, Some(5)),
            edge("A", "B", E::Calls, Some(9)),
            edge("A", "B", E::Calls, None),
            edge("A", "B", E::References, Some(2)),
        ],
        vec![],
    );
    let out = g.outgoing_edges("A", &[]);
    let got = ids(&out, |e| format!("{}>{}:{:?}", e.kind, e.target, e.line));
    assert_eq!(
        got,
        [
            "calls>B:None",
            "calls>B:Some(9)",
            "calls>C:Some(5)",
            "references>B:Some(2)",
            "type_of>C:Some(1)"
        ]
    );
    assert_eq!(g.outgoing_edges("A", &[E::References, E::TypeOf]).len(), 2);
}

#[test]
fn incoming_edges_sort_by_kind_then_source() {
    let g = InMemoryGraph::new(
        vec![],
        vec![
            edge("Z", "T", E::Calls, Some(1)),
            edge("A", "T", E::References, Some(1)),
            edge("B", "T", E::Calls, Some(1)),
        ],
        vec![],
    );
    let got = ids(&g.incoming_edges("T", &[]), |e| {
        format!("{}<{}", e.kind, e.source)
    });
    assert_eq!(got, ["calls<B", "calls<Z", "references<A"]);
}

#[test]
fn batch_edges_follow_the_ids_given_each_once() {
    let g = InMemoryGraph::new(
        vec![],
        vec![
            edge("A", "X", E::Extends, None),
            edge("B", "Y", E::Extends, None),
            edge("A", "W", E::Contains, None),
        ],
        vec![],
    );
    let list = ["B".to_string(), "A".to_string(), "B".to_string()];
    let got = ids(&g.outgoing_edges_from(&list, &[E::Extends]), |e| {
        e.target.clone()
    });
    assert_eq!(got, ["Y", "X"]);
    let got = ids(&g.incoming_edges_to(&["X".into(), "W".into()], &[]), |e| {
        e.source.clone()
    });
    assert_eq!(got, ["A", "A"]);
}

#[test]
fn node_lists_use_the_fork_orders() {
    let ts = Language::Typescript;
    let g = InMemoryGraph::new(
        vec![
            node("n2", K::Function, "f", "f", "b.ts", ts, 1),
            node("n1", K::Function, "f", "f", "a.ts", ts, 9),
            node("n0", K::Function, "f", "f", "a.ts", ts, 9),
            node("n3", K::Class, "C", "C", "a.ts", ts, 2),
        ],
        vec![],
        vec![file("b.ts", ts), file("a.ts", ts)],
    );
    assert_eq!(
        ids(&g.nodes_by_name("f"), |n| n.id.clone()),
        ["n0", "n1", "n2"]
    );
    assert_eq!(
        ids(&g.nodes_by_file("a.ts"), |n| n.id.clone()),
        ["n3", "n0", "n1"]
    );
    assert_eq!(
        ids(&g.nodes_by_kind(K::Function), |n| n.id.clone()),
        ["n0", "n1", "n2"]
    );
    assert_eq!(ids(&g.all_files(), |f| f.path.clone()), ["a.ts", "b.ts"]);
    assert!(g.has_files_of_language(ts));
    assert!(!g.has_files_of_language(Language::Cobol));
    assert_eq!(g.node_count(), 4);
    assert_eq!(g.node_count_by_kind(K::Function), 3);
    let ids_wanted = ["n3".to_string(), "missing".to_string()];
    let found = g.nodes_by_ids(&ids_wanted);
    assert_eq!(found.len(), 1);
    assert!(g.node_by_id("n3").is_some() && g.node_by_id("missing").is_none());
}

#[test]
fn file_dependencies_follow_every_edge_kind_but_contains() {
    let g = graph_fixture();
    let deps = g.dependency_file_paths("src/main.ts");
    assert!(
        deps.contains(&"src/utils.ts".to_string()) && deps.contains(&"src/derived.ts".to_string())
    );
    assert!(g
        .dependency_file_paths("src/derived.ts")
        .contains(&"src/base.ts".to_string()));
    assert!(g
        .dependent_file_paths("src/base.ts")
        .contains(&"src/derived.ts".to_string()));
    assert_eq!(g.edge_count_by_kind(E::Extends), 1);
    for f in [
        "src/main.ts",
        "src/utils.ts",
        "src/base.ts",
        "src/derived.ts",
    ] {
        assert!(!g.dependency_file_paths(f).contains(&f.to_string()));
        assert!(!g.dependent_file_paths(f).contains(&f.to_string()));
    }
}

#[test]
fn cobol_lookups_ignore_ascii_case_and_match_the_stem_range() {
    let cob = Language::Cobol;
    let g = InMemoryGraph::new(
        vec![
            node("i2", K::Import, "CUSTREC", "CUSTREC", "b.cbl", cob, 4),
            node("i1", K::Import, "custrec", "custrec", "a.cbl", cob, 9),
            node("i0", K::Import, "CUSTREC", "CUSTREC", "a.cbl", cob, 3),
            node(
                "f1",
                K::File,
                "CUSTREC.cpy",
                "CUSTREC.cpy",
                "cpy/CUSTREC.cpy",
                cob,
                1,
            ),
            node(
                "f2",
                K::File,
                "custrec-x.cpy",
                "custrec-x.cpy",
                "cpy/custrec-x.cpy",
                cob,
                1,
            ),
            node(
                "f0",
                K::File,
                "custrec.cbl",
                "custrec.cbl",
                "a/custrec.cbl",
                cob,
                1,
            ),
        ],
        vec![],
        vec![],
    );
    assert_eq!(
        ids(&g.cobol_includes_by_member("CustRec", 10), |n| n.id.clone()),
        ["i0", "i1", "i2"]
    );
    assert_eq!(
        ids(&g.cobol_includes_by_member("CUSTREC", 2), |n| n.id.clone()),
        ["i0", "i1"]
    );
    assert_eq!(
        ids(&g.cobol_files_by_stem("custrec"), |n| n.id.clone()),
        ["f0", "f1"]
    );
}

// codechi:test zut
use crate::done::overlay::{judge_no_copy, LayerEntry, StateFile};

fn file(name: &str, sha256: &str) -> StateFile {
    StateFile { name: name.into(), size: 10, sha256: sha256.into() }
}

fn own_layer(generation: Option<u64>) -> LayerEntry {
    LayerEntry { folder: "/x/wt".into(), revision: Some("c2".into()), generation, graph: None }
}

fn graph_layer(folder: &str, revision: &str) -> LayerEntry {
    LayerEntry { folder: folder.into(), revision: Some(revision.into()), generation: None, graph: Some("g1".into()) }
}

#[test]
fn zut_judge_no_copy() {
    let base = [file("ccting.db", "b1"), file("ccting-search.db", "b2")];
    for (case, layers, own, state, pass, evidence) in [
        ("an own layer over the base commit's graph, no copy", vec![own_layer(Some(1)), graph_layer("main", "c1")],
            vec![file("ccting-own-1.db", "o1")], vec![file("graphs/g1.db", "p1"), file("registry.db", "r1")], true,
            "layers [/x/wt@c2[gen 1], main@c1[graph g1]]; base commit c1; copies in own []; graph file graphs/g1.db; \
             graph duplicates []"),
        ("one layer only, as develop gives it", vec![own_layer(None)],
            vec![file("ccting.db", "o1")], vec![], false,
            "layers [/x/wt@c2[]]; base commit c1; copies in own []; graph file none; graph duplicates []"),
        ("the graph's revision is not the base commit", vec![own_layer(Some(1)), graph_layer("main", "c9")],
            vec![file("ccting-own-1.db", "o1")], vec![file("graphs/g1.db", "p1")], false,
            "layers [/x/wt@c2[gen 1], main@c9[graph g1]]; base commit c1; copies in own []; graph file graphs/g1.db; \
             graph duplicates []"),
        ("the graph's folder is not main", vec![own_layer(Some(1)), graph_layer("work", "c1")],
            vec![file("ccting-own-1.db", "o1")], vec![file("graphs/g1.db", "p1")], false,
            "layers [/x/wt@c2[gen 1], work@c1[graph g1]]; base commit c1; copies in own []; graph file graphs/g1.db; \
             graph duplicates []"),
        ("the own layer second", vec![graph_layer("main", "c1"), own_layer(Some(1))],
            vec![file("ccting-own-1.db", "o1")], vec![file("graphs/g1.db", "p1")], false,
            "layers [main@c1[graph g1], /x/wt@c2[gen 1]]; base commit c1; copies in own []; graph file none; \
             graph duplicates []"),
        ("an own file with a base file's content", vec![own_layer(Some(1)), graph_layer("main", "c1")],
            vec![file("ccting-own-1.db", "o1"), file("ccting-own-2.db", "b2")], vec![file("graphs/g1.db", "p1")],
            false,
            "layers [/x/wt@c2[gen 1], main@c1[graph g1]]; base commit c1; copies in own [ccting-own-2.db]; \
             graph file graphs/g1.db; graph duplicates []"),
        ("an own file with the graph file's content", vec![own_layer(Some(1)), graph_layer("main", "c1")],
            vec![file("ccting-own-1.db", "p1")], vec![file("graphs/g1.db", "p1")], false,
            "layers [/x/wt@c2[gen 1], main@c1[graph g1]]; base commit c1; copies in own [ccting-own-1.db]; \
             graph file graphs/g1.db; graph duplicates []"),
        ("an own file matching a state file other than the graph", vec![own_layer(Some(1)), graph_layer("main", "c1")],
            vec![file("ccting-own-1.db", "r1")], vec![file("graphs/g1.db", "p1"), file("registry.db", "r1")], true,
            "layers [/x/wt@c2[gen 1], main@c1[graph g1]]; base commit c1; copies in own []; graph file graphs/g1.db; \
             graph duplicates []"),
        ("the graph's file missing from the graphs folder", vec![own_layer(Some(1)), graph_layer("main", "c1")],
            vec![file("ccting-own-1.db", "o1")], vec![file("graphs/g7.db", "p7")], false,
            "layers [/x/wt@c2[gen 1], main@c1[graph g1]]; base commit c1; copies in own []; graph file none; \
             graph duplicates []"),
        ("the graph kept twice under two names", vec![own_layer(Some(1)), graph_layer("main", "c1")],
            vec![file("ccting-own-1.db", "o1")], vec![file("graphs/g1-old.db", "p1"), file("graphs/g1.db", "p1")],
            false,
            "layers [/x/wt@c2[gen 1], main@c1[graph g1]]; base commit c1; copies in own []; graph file graphs/g1.db; \
             graph duplicates [graphs/g1-old.db]"),
        ("a copy of the graph outside graphs/", vec![own_layer(Some(1)), graph_layer("main", "c1")],
            vec![file("ccting-own-1.db", "o1")], vec![file("graphs/g1.db", "p1"), file("backup/g1.db", "p1")], false,
            "layers [/x/wt@c2[gen 1], main@c1[graph g1]]; base commit c1; copies in own []; graph file graphs/g1.db; \
             graph duplicates [backup/g1.db]"),
    ] {
        let got = judge_no_copy(&layers, "c1", &base, &own, &state);
        assert_eq!((got.id.as_str(), got.pass, got.evidence.as_str()), ("6a1", pass, evidence), "{case}");
        assert_eq!((got.owner.as_str(), got.site.as_str()), ("sync", "docs/SPEC-ting-server.md:131"), "{case}");
    }
}

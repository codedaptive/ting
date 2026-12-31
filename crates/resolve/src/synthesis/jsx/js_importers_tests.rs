// codechi:test zut
use std::collections::BTreeSet;

use super::js_importers;
use crate::synthesis::synthesis_graph_tests::CountingGraph;
use crate::synthesis::LayerHeld;
use ::resolve_base::test_support::node;
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn batches_targets_and_distinct_sources_for_js_importers() {
    let mut graph = CountingGraph::default();
    for (path, language) in [
        ("page.jsx", Language::Jsx),
        ("app.jsx", Language::Jsx),
        ("lib.ts", Language::Typescript),
        ("other.go", Language::Go),
    ] {
        graph.fixture.ctx.add_file(path, "");
        graph.fixture.ctx.add_node(node(path, NodeKind::File, path, path, path, language, 1));
    }
    graph.fixture.ctx.add_node(node("Page", NodeKind::Function, "Page", "Page", "page.jsx", Language::Jsx, 1));
    graph.fixture.connect("app.jsx", "page.jsx", EdgeKind::Imports);
    graph.fixture.connect("app.jsx", "Page", EdgeKind::Calls);
    graph.fixture.connect("lib.ts", "Page", EdgeKind::References);
    graph.fixture.connect("other.go", "Page", EdgeKind::Calls);
    let ctx = &graph.fixture.ctx;
    for (path, expected, edges, nodes) in [
        ("gone.jsx", BTreeSet::new(), 0, 0),
        ("lib.ts", BTreeSet::new(), 1, 0),
        ("page.jsx", BTreeSet::from(["app.jsx".into(), "lib.ts".into()]), 1, 1),
    ] {
        let held = LayerHeld::new(ctx, &BTreeSet::from([path.into()]));
        assert_eq!(js_importers(&graph, ctx, &held), expected, "{path}");
        assert_eq!(graph.singles.get(), 0, "{path}");
        assert_eq!(graph.direct_batches.replace(0), edges, "{path}");
        assert_eq!(graph.node_batches.replace(0), nodes, "{path}");
    }
}

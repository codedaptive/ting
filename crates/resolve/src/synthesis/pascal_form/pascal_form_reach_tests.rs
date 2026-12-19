use super::pascal_form_edges;
use crate::synthesis::layer_fixture_tests::{assert_layer_matches_full, Fixture};
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn zut_layer_path_reach_pascal_form() {
    for form in ["src/Main.DfM", "src/Main.fMx"] {
        let mut graph = Fixture::default();
        let unit = "src/Main.pas";
        for (id, path) in [("unit", unit), ("form", form)] {
            graph.ctx.add_file(path, "");
            graph.ctx.add_node(node(id, NodeKind::File, path, path, path, Language::Pascal, 1));
        }
        let edges = pascal_form_edges(&graph, &graph.ctx);
        let pairs: Vec<_> = edges.iter().map(|e| (e.source.as_str(), e.target.as_str())).collect();
        assert_eq!(pairs, [("unit", "form")], "{form}");
        assert_layer_matches_full(&graph, &[form]);
        assert_layer_matches_full(&graph, &[unit]);
    }
}

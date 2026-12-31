use crate::synthesis::{assert_layer_matches_full, layer_synthesis, Fixture};
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn layer_mybatis_requires_one_mapper_across_the_merged_view() {
    for (path, ambiguous, expected) in [
        ("m.xml", false, vec![("java", "xml")]),
        ("M.java", false, vec![("java", "xml")]),
        ("M.java", true, vec![]),
        ("m.xml", true, vec![]),
    ] {
        let mut graph = Fixture::default();
        for (id, file, lang, qualified) in [
            ("xml", "m.xml", Language::Xml, "pkg.M::get"),
            ("java", "M.java", Language::Java, "pkg::M::get"),
            ("kotlin", "M.kt", Language::Kotlin, "other::M::get"),
        ] {
            if id == "kotlin" && !ambiguous {
                continue;
            }
            graph.ctx.add_file(file, "");
            graph.ctx.add_node(node(id, NodeKind::Method, "get", qualified, file, lang, 1));
        }
        let result = layer_synthesis(&graph, &graph.ctx, &[path.to_owned()].into(), &Default::default());
        let pairs: Vec<_> = result.edges.iter().map(|e| (e.source.as_str(), e.target.as_str())).collect();
        assert_eq!(pairs, expected, "{path}");
        assert_layer_matches_full(&graph, &[path]);
    }
}

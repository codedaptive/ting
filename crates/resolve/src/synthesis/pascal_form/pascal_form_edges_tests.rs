// codechi:test rit
//! Fork 4fdda779 callback-synthesizer.ts:3666-3688.
use super::pascal_form_edges;
use crate::synthesis::staged_synthesis_graph_tests::Graph;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Edge, EdgeKind, Language, NodeKind, Provenance};

fn pascal_edge(source: &str, target: &str, line: u32, registered_at: &str) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind: EdgeKind::References,
        metadata: Some(serde_json::Map::from_iter([
            ("synthesizedBy".into(), "pascal-form".into()),
            ("registeredAt".into(), registered_at.into()),
        ])),
        line: Some(line),
        column: None,
        provenance: Some(Provenance::Heuristic),
    }
}

#[test]
fn zut_pascal_form_edges() {
    // (case, indexed files with their file node's id and start line, expected edges)
    let rows: [(&str, &[(&str, &str, u32)], Vec<Edge>); 4] = [
        (
            "pas and dfm pair",
            &[("src/UAbout.pas", "unit", 3), ("src/UAbout.dfm", "form", 1)],
            vec![pascal_edge("unit", "form", 3, "src/UAbout.pas")],
        ),
        (
            "pas and fmx pair",
            &[("Main.fmx", "form", 1), ("Main.pas", "unit", 7)],
            vec![pascal_edge("unit", "form", 7, "Main.pas")],
        ),
        ("dfm with no pas", &[("Orphan.dfm", "form", 1), ("Other.pas", "unit", 1)], vec![]),
        (
            "upper-case DFM suffix looks for lowercase pas",
            &[("Big.DFM", "form", 1), ("Big.pas", "unit", 2), ("Up.DFM", "upform", 1), ("Up.PAS", "upunit", 1)],
            vec![pascal_edge("unit", "form", 2, "Big.pas")],
        ),
    ];
    for (case, files, expected) in rows {
        let mut ctx = MemoryContext::default();
        for &(path, id, line) in files {
            ctx.add_file(path, "");
            ctx.add_node(node(id, NodeKind::File, path, path, path, Language::Pascal, line));
        }
        assert_eq!(pascal_form_edges(&Graph::default(), &ctx), expected, "{case}");
    }
}

// codechi:test rit
//! Fork 4fdda779 callback-synthesizer.ts:869-879 (`isGoEmbedding`).

use super::is_go_embedding;
use ::shared::{Edge, EdgeKind, NodeKind, Provenance};

fn kind_of(id: &str) -> Option<NodeKind> {
    match id {
        "s" => Some(NodeKind::Struct),
        "t" => Some(NodeKind::TypeAlias),
        "i" | "j" => Some(NodeKind::Interface),
        _ => None,
    }
}

#[test]
fn zut_is_go_embedding() {
    let rows = [
        ("s", "i", Some(Provenance::TreeSitter), true),
        ("s", "i", None, true),
        ("s", "i", Some(Provenance::Scip), true),
        ("s", "i", Some(Provenance::Heuristic), false),
        ("s", "t", None, true),
        ("t", "s", None, true),
        ("i", "j", None, true),
        ("i", "s", None, false),
        ("s", "x", None, false),
        ("i", "x", None, false),
        ("x", "s", None, true),
    ];
    for (source, target, provenance, want) in rows {
        let edge = Edge {
            source: source.into(),
            target: target.into(),
            kind: EdgeKind::Extends,
            metadata: None,
            line: None,
            column: None,
            provenance,
        };
        assert_eq!(is_go_embedding(&edge, &kind_of), want, "{source} -> {target} {provenance:?}");
    }
}

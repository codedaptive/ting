// codechi:test rit
use std::collections::HashSet;

use ::resolve_base::test_support::node;
use ::shared::{Edge, EdgeKind, Language, NodeKind, Provenance};

use super::push_rendered::push_rendered;

fn rendered(via: &str, wrapped: bool) -> Edge {
    let mut metadata = serde_json::Map::new();
    metadata.insert("synthesizedBy".into(), "jsx-render".into());
    metadata.insert("via".into(), via.into());
    if wrapped {
        metadata.insert("wrapped".into(), true.into());
    }
    Edge {
        source: "page".into(),
        target: "card".into(),
        kind: EdgeKind::Calls,
        line: Some(7),
        column: None,
        provenance: Some(Provenance::Heuristic),
        metadata: Some(metadata),
    }
}

#[test]
fn one_heuristic_call_per_pair_at_the_parents_first_line() {
    // 4fdda779 callback-synthesizer.ts:2783-2790.
    let parent = node("page", NodeKind::Function, "Page", "Page", "src/a.jsx", Language::Jsx, 7);
    let child = node("card", NodeKind::Function, "Card", "Card", "src/b.jsx", Language::Jsx, 1);
    let (mut edges, mut seen) = (Vec::new(), HashSet::new());
    assert!(push_rendered(&mut edges, &mut seen, &parent, &child, "Card", false));
    assert!(!push_rendered(&mut edges, &mut seen, &parent, &child, "Other", true));
    assert_eq!(edges, vec![rendered("Card", false)]);
}

#[test]
fn a_wrapper_edge_says_it_is_wrapped() {
    // 4fdda779 callback-synthesizer.ts:2641-2645: `{ synthesizedBy: 'jsx-render', via: name, wrapped: true }`.
    let parent = node("page", NodeKind::Component, "Page", "Page", "src/a.jsx", Language::Jsx, 7);
    let child = node("card", NodeKind::Function, "Card", "Card", "src/b.jsx", Language::Jsx, 1);
    let (mut edges, mut seen) = (Vec::new(), HashSet::new());
    assert!(push_rendered(&mut edges, &mut seen, &parent, &child, "Card", true));
    assert_eq!(edges, vec![rendered("Card", true)]);
}

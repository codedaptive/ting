// codechi:test zut
//! Nix language entry routes to the same extractor as the markup entry.

use ::shared::{Language, Node, NodeKind};

/// Fork __tests__/extraction.test.ts:331-361, routed through extractFromSource.
#[test]
fn nix_language_source_matches_markup_route() {
    let source = "let f = x: x; in { value = f 1; }\n";
    let routed = ::extract::extract_language_source("default.nix", source, Language::Nix);
    assert!(routed.is_ok(), "Nix language source is refused: {routed:?}");
    let direct = ::extract::extract_markup_file("default.nix", source, Language::Nix);
    assert!(direct.is_ok(), "Nix markup source is refused: {direct:?}");
    let routed = routed.unwrap_or_default();
    let direct = direct.unwrap_or_default();
    let keys = |nodes: &[Node]| -> Vec<(String, NodeKind, String, u32, u32)> {
        nodes.iter().map(|n| (n.id.clone(), n.kind, n.name.clone(), n.start_line, n.end_line)).collect()
    };
    assert_eq!(keys(&routed.nodes), keys(&direct.nodes));
    assert_eq!(routed.unresolved_references, direct.unresolved_references);
    assert!(routed.nodes.iter().any(|n| n.kind == NodeKind::Function && n.name == "f"));
}

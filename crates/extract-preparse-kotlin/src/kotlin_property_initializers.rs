//! A property's code children (kotlin.ts:60-89 at 4fdda779, kotlinPropertyInitializers): the named child after
//! `=`, a `property_delegate`, and an accessor nested on the declaration's own line. The grammar has no fields,
//! hence the `=` anchor; an accessor on its own line is a sibling and is not reached here.

use ::tree_sitter::Node;

pub(super) fn kotlin_property_initializers(node: Node) -> Vec<Node> {
    let mut out = Vec::new();
    let mut after_eq = false;
    for child in node.children(&mut node.walk()) {
        if !child.is_named() {
            after_eq |= child.kind() == "=";
            continue;
        }
        if after_eq {
            out.push(child);
            after_eq = false;
        } else if matches!(child.kind(), "property_delegate" | "getter" | "setter") {
            out.push(child);
        }
    }
    out
}

//! The field and method-call chain a Rust method call is written on (f2b04c92 tree-sitter.ts:558-594).

use crate::receivers::{is_word_name, RUST_RECEIVER_CHAIN_MAX_LINKS};
use ::tree_sitter::Node;
use crate::positions::WalkSource;

/// `self.services.store`, `self.store()`, `vis.map`, `self.0`, `x.get::<u8>(1)`: each field by its name or index,
/// each call as `name()` with its arguments and turbofish dropped, rooted at `self` or a name. None for any other
/// receiver (a path's call, a literal, parentheses, `?`, `.await`, an index, a macro) and past
/// `RUST_RECEIVER_CHAIN_MAX_LINKS` links (a longer chain keeps the bare method name).
pub(crate) fn rust_receiver_chain(node: Node, source: &WalkSource<'_>) -> Option<String> {
    let mut links: Vec<String> = Vec::new();
    let mut cur = Some(node);
    while let Some(link) = cur.filter(|_| links.len() <= RUST_RECEIVER_CHAIN_MAX_LINKS) {
        if matches!(link.kind(), "self" | "identifier") {
            let root = source.node_text(link);
            if links.is_empty() || !is_word_name(root) {
                return None;
            }
            links.push(root.to_string());
            links.reverse();
            return Some(links.join("."));
        }
        let call = link.kind() == "call_expression";
        let field_of = if call {
            link.child_by_field_name("function").map(|f| match f.kind() {
                "generic_function" => f.child_by_field_name("function"),
                _ => Some(f),
            })?
        } else {
            Some(link)
        };
        let field_of = field_of.filter(|f| f.kind() == "field_expression")?;
        let name = field_of.child_by_field_name("field").map_or("", |f| source.node_text(f));
        let named = is_word_name(name) || (!call && !name.is_empty() && name.bytes().all(|b| b.is_ascii_digit()));
        if !named {
            return None;
        }
        links.push(if call { format!("{name}()") } else { name.to_string() });
        cur = field_of.child_by_field_name("value");
    }
    None
}

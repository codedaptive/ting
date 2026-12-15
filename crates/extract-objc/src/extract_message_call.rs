//! A message send is a call of its selector (tree-sitter.ts `extractCall`'s `message_expression` branch,
//! 6010-6095 at 4fdda779). Every other call node is left to the default call extraction.

use super::objc_message_selector;
use ::extract_base::tree_sitter::ExtractorContext;
use ::extract_base::tree_sitter::WalkSource;
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;

/// Receivers that name no type to resolve the selector on.
const SKIP_RECEIVERS: [&str; 2] = ["self", "super"];

/// For a `message_expression`, adds a `Calls` reference from the current scope at the message: `rs.next` for
/// `[rs next]`, the bare selector for a `self` or `super` receiver, and `Foo.create().run` for the class-factory
/// chain `[[Foo create] run]`. A capitalized receiver (`[SDImageCache alloc]`) is a class, so it is also referenced
/// first, at the receiver. True for every message (handled, even with nothing to add); false for any other node.
pub(super) fn extract_message_call(node: Node, ctx: &mut ExtractorContext) -> bool {
    if node.kind() != "message_expression" {
        return false;
    }
    if !ctx.node_stack.last().is_some_and(|id| !id.is_empty()) {
        return true;
    }
    let source = ctx.walk_source();
    let Some(selector) = objc_message_selector(node, &source) else {
        return true;
    };
    let name = match node.child_by_field_name("receiver") {
        Some(receiver) if receiver.kind() != "message_expression" => {
            let text = source.node_text(receiver);
            if text.is_empty() || SKIP_RECEIVERS.contains(&text) {
                selector
            } else {
                if is_class_name(text) {
                    ctx.add_ref(text.to_string(), EdgeKind::References, receiver);
                }
                format!("{text}.{selector}")
            }
        }
        Some(receiver) if is_word(&selector) => class_factory_chain(receiver, &source, &selector).unwrap_or(selector),
        _ => selector,
    };
    ctx.add_ref(name, EdgeKind::Calls, node);
    true
}

/// `Class.selector().outer` for an inner class message: the resolver infers `outer`'s class from what
/// `Class.selector` returns. None for an instance chain (`[[obj foo] bar]`) or an inner message with no keyword.
fn class_factory_chain(inner: Node, source: &WalkSource<'_>, outer: &str) -> Option<String> {
    let receiver = inner.child_by_field_name("receiver").filter(|r| r.kind() == "identifier")?;
    let class = source.node_text(receiver);
    if !class.starts_with(|c: char| c.is_ascii_uppercase()) {
        return None;
    }
    Some(format!("{class}.{}().{outer}", objc_message_selector(inner, source)?))
}

/// `/^[A-Z][A-Za-z0-9_]*$/`.
fn is_class_name(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_uppercase()) && is_word(text)
}

/// `/^\w+$/`.
fn is_word(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

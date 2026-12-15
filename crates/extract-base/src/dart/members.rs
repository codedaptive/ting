use super::constructors::dart_ctor_info;
use crate::syntax::named_child_of_kind;
use ::tree_sitter::Node;
use crate::positions::WalkSource;

// DART_MEMBER_BODIES, fork 4fdda779 languages/dart.ts:122-123.

/// The bodies a Dart field `declaration` can sit in: a class's or mixin's, an extension's, an enum's.
pub(super) fn is_dart_member_body(kind: &str) -> bool {
    matches!(kind, "class_body" | "extension_body" | "enum_body")
}

// isDartFieldOrTopLevelEntry, fork 4fdda779 languages/dart.ts:128-140.

/// Whether an `initialized_identifier` declares a top-level variable or a field (its `declaration` sits in a
/// class's, mixin's, extension's or enum's body), not the second variable of a local declaration
/// (`for (var i = 0, j = n(); …)`), which a function body's walk covers.
pub(super) fn is_dart_field_or_top_level_entry(node: Node) -> bool {
    let Some(owner) = node
        .parent()
        .filter(|l| l.kind() == "initialized_identifier_list")
        .and_then(|l| l.parent())
    else {
        return false;
    };
    owner.kind() == "program" || (owner.kind() == "declaration" && owner.parent().is_some_and(|b| is_dart_member_body(b.kind())))
}

// dartInnerSignature, fork 4fdda779 languages/dart.ts:308-320.

/// The function, getter or setter signature a `method_signature` wraps (Dart nests a method's signature one
/// level); any other node, or a wrapper holding none of them, is its own signature.
pub(super) fn dart_inner_signature(node: Node) -> Node {
    if node.kind() != "method_signature" {
        return node;
    }
    node.named_children(&mut node.walk())
        .find(|c| matches!(c.kind(), "function_signature" | "getter_signature" | "setter_signature"))
        .unwrap_or(node)
}

// extractDartReturnType, fork 4fdda779 languages/dart.ts:395-415.

/// The declared return type as a bare type name, for chained static-factory and fluent calls (#750): the first
/// `type_identifier` of the signature, which for `List<Foo>` is the container (its arguments are a sibling), and
/// for `p.Bar` its last segment. A constructor returns its class. A name that is not `[A-Za-z_][A-Za-z0-9_]*`
/// gives None. A `type_identifier` holds no type arguments, so the fork's `<…>` strip has nothing to remove here.
pub(super) fn dart_return_type(node: Node, source: &WalkSource<'_>) -> Option<String> {
    if let Some((class_name, _)) = dart_ctor_info(node, *source) {
        return Some(class_name.to_string());
    }
    let written = source
        .node_text(named_child_of_kind(dart_inner_signature(node), "type_identifier")?)
        .trim();
    let last = written.rsplit('.').next()?;
    let mut chars = last.chars();
    let head = chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_');
    (head && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')).then(|| last.to_string())
}

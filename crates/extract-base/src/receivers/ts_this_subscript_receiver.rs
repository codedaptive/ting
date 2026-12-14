//! A TS/JS receiver that subscripts the enclosing class's object (f2b04c92 tree-sitter.ts:718-737).

use crate::receivers::{peel_ts_js_receiver, quoted_identifier};
use ::tree_sitter::Node;
use crate::positions::WalkSource;

/// An element of a field, `this.<field>[k]` as `this.<field>[]`, or a field named by a string key, `this['svc']` as
/// `this.svc`. None for any other subscript.
pub(crate) fn ts_this_subscript_receiver(node: Node, source: &WalkSource<'_>) -> Option<String> {
    if node.kind() != "subscript_expression" {
        return None;
    }
    let object = peel_ts_js_receiver(node.child_by_field_name("object")?);
    if object.kind() == "this" {
        let key = quoted_identifier(node.child_by_field_name("index"), source)?;
        return Some(format!("this.{key}"));
    }
    if object.kind() != "member_expression" || object.child_by_field_name("object").map(|o| o.kind()) != Some("this") {
        return None;
    }
    let property = object
        .child_by_field_name("property")
        .filter(|p| matches!(p.kind(), "property_identifier" | "private_property_identifier"))?;
    Some(format!("this.{}[]", source.node_text(property)))
}

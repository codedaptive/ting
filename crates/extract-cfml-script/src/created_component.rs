//! The fork's `cfmlCreatedComponent` (cfscript.ts, #2652).

use super::{is_component_path, literal_string};
use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

/// The component `createObject("component", "a.b.Batch")` makes, as written; also the one-argument
/// `createObject("a.b.Batch")` (Lucee, ACF) and the named `createObject(type="component", component="a.b.Batch")`.
/// `None` for any other call, another type of object (`createObject("java", …)`), and a name built at runtime.
pub(crate) fn created_component(call: Node, source: &WalkSource<'_>) -> Option<String> {
    if call.kind() != "call_expression" {
        return None;
    }
    let function = call.child_by_field_name("function").filter(|f| f.kind() == "identifier")?;
    if !source.node_text(function).eq_ignore_ascii_case("createobject") {
        return None;
    }
    let args: Vec<Node> = call.child_by_field_name("arguments").map_or_else(Vec::new, |a| {
        let mut cursor = a.walk();
        a.named_children(&mut cursor).collect()
    });
    // `None` is a type not written; `Some(None)` one written but not as a literal.
    let (kind, name) = match args.as_slice() {
        [] => (None, None),
        named if named.iter().all(|a| a.kind() == "assignment_expression") => named_arguments(named, source),
        [only] => (None, literal_string(Some(*only), source)),
        [kind, name, ..] => (Some(literal_string(Some(*kind), source)), literal_string(Some(*name), source)),
    };
    if kind.is_some_and(|k| !k.is_some_and(|k| k.eq_ignore_ascii_case("component"))) {
        return None;
    }
    name.filter(|n| is_component_path(n))
}

/// `type=` and `component=` among named arguments; a later one of the same key wins.
fn named_arguments(args: &[Node], source: &WalkSource<'_>) -> (Option<Option<String>>, Option<String>) {
    let (mut kind, mut name) = (None, None);
    for arg in args {
        let key = arg.child_by_field_name("left").unwrap_or(*arg);
        let value = literal_string(arg.child_by_field_name("right"), source);
        match source.node_text(key).to_lowercase().as_str() {
            "type" => kind = Some(value),
            "component" => name = value,
            _ => {}
        }
    }
    (kind, name)
}

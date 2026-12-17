//! `wrapped_component`: the component a value wraps, which is what it renders (4fdda779 frameworks/react.ts:842-858).

use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;

use resolve_react_scopes::is_component_kind;
use crate::handed_component::handed_component;

/// The function the value holds (`const Application = observer(function Application() {…})`): an inner component,
/// function or class within its lines, qualified under it, with the value's name or, when it is the only one, ending
/// where the value ends. With inner nodes and none of those, `None`: never a helper inside an arrow the graph has no
/// node for. With no inner nodes, the component of its own file a wrapper call is handed (`handed_component`).
pub fn wrapped_component(value: &Node, ctx: &dyn ResolutionContext) -> Option<Node> {
    let nodes = ctx.get_nodes_in_file(&value.file_path);
    let qualified_under = format!("{}::", value.qualified_name);
    let inner: Vec<&Node> = nodes
        .iter()
        .filter(|n| {
            is_component_kind(n.kind)
                && n.qualified_name.strip_prefix(&qualified_under) == Some(n.name.as_str())
                && n.start_line >= value.start_line
                && n.end_line <= value.end_line
        })
        .collect();
    let held = inner
        .iter()
        .find(|n| n.name == value.name)
        .or(match inner.as_slice() {
            [only] if only.end_line == value.end_line => Some(only),
            _ => None,
        });
    if held.is_some() || !inner.is_empty() {
        return held.map(|n| (*n).clone());
    }
    handed_component(value, ctx, &nodes)
}

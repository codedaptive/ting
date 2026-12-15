//! `vue_template_call_refs`: the fork's `VueExtractor.extractTemplateCalls`.

use std::collections::HashMap;

use ::source_model::js::js_view;
use ::source_model::js::line_starts;
use extract_base::sfc::markup_ref;
use crate::template::vue_template_calls;
use ::shared_model::Edge;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::UnresolvedReference;

/// The calls the template of the Vue component `source` (UTF-16, at `file_path`) makes, as the component's (node
/// `component`), each at the line and column (UTF-16) it is written at. A bare call to one of the component's own
/// Options API methods (a method node in `nodes` qualified `<component>::<name>`) is a `calls` edge to it, as
/// resolution would not bind a call without `this.` to a method; every other call is a `calls` reference.
pub(crate) fn vue_template_call_refs(
    source: &[u16],
    nodes: &[Node],
    component: &Node,
    file_path: &str,
) -> (Vec<Edge>, Vec<UnresolvedReference>) {
    let (mut edges, mut refs) = (Vec::new(), Vec::new());
    let calls = vue_template_calls(source);
    if calls.is_empty() {
        return (edges, refs);
    }
    let own: HashMap<&str, &str> = nodes
        .iter()
        .filter(|n| n.kind == NodeKind::Method && n.qualified_name == format!("{}::{}", component.name, n.name))
        .map(|n| (n.name.as_str(), n.id.as_str()))
        .collect();
    let starts = line_starts(&js_view(source));
    let mut line = 0;
    for call in calls {
        // Calls come in source order, so the line only moves forward.
        while line + 1 < starts.len() && starts[line + 1] <= call.offset {
            line += 1;
        }
        let column = u32::try_from(call.offset - starts[line]).unwrap_or(u32::MAX);
        let line_no = u32::try_from(line + 1).unwrap_or(u32::MAX);
        let own_method = if call.name.contains('.') { None } else { own.get(call.name.as_str()) };
        if let Some(&target) = own_method {
            edges.push(Edge {
                source: component.id.clone(),
                target: target.to_string(),
                kind: EdgeKind::Calls,
                metadata: None,
                line: Some(line_no),
                column: Some(column),
                provenance: None,
            });
            continue;
        }
        refs.push(markup_ref(&component.id, &call.name, EdgeKind::Calls, line_no, column, file_path, Language::Vue));
    }
    (edges, refs)
}

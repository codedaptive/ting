//! The fork's context JSON projection, excluding storage and resolver-only fields.
use crate::TaskContext;
use serde_json::{json, Value};
use shared_model::Node;
fn node(n: &Node) -> Value {
    // Insertion order is part of the formatter's text, so project explicitly rather than removing fields.
    let mut value = json!({"id":n.id,"kind":n.kind,"name":n.name,"qualifiedName":n.qualified_name,
        "filePath":n.file_path,"language":n.language,"startLine":n.start_line,"endLine":n.end_line});
    for (key, optional) in [
        ("signature", n.signature.as_ref().map(|v| json!(v))),
        ("docstring", n.docstring.as_ref().map(|v| json!(v))),
        ("visibility", n.visibility.as_ref().map(|v| json!(v))),
        ("isExported", n.is_exported.map(|v| json!(v))),
        ("isAsync", n.is_async.map(|v| json!(v))),
        ("isStatic", n.is_static.map(|v| json!(v))),
    ] {
        if let Some(present) = optional {
            value[key] = present;
        }
    }
    value
}
pub fn format_context_as_json(c: &TaskContext) -> Result<String, String> {
    let edges = c
        .subgraph
        .edges
        .iter()
        .map(|e| {
            let mut v = json!({"source":e.source,"target":e.target,"kind":e.kind});
            if let Some(line) = e.line {
                v["line"] = json!(line);
            }
            if let Some(column) = e.column {
                v["column"] = json!(column);
            }
            v
        })
        .collect::<Vec<_>>();
    let blocks=c.code_blocks.iter().map(|b|{let mut v=json!({"filePath":b.file_path,"startLine":b.start_line,"endLine":b.end_line,"language":b.language,"content":b.content});if let Some(n)=&b.node {v["nodeName"]=json!(n.name);v["nodeKind"]=json!(n.kind);}v}).collect::<Vec<_>>();
    let data = json!({"query":c.query,"summary":c.summary,"entryPoints":c.entry_points.iter().map(node).collect::<Vec<_>>(),"nodes":c.subgraph.nodes().iter().map(node).collect::<Vec<_>>(),"edges":edges,"codeBlocks":blocks,"relatedFiles":c.related_files,"stats":c.stats});
    serde_json::to_string_pretty(&data).map_err(|e| e.to_string())
}

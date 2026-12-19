use crate::synthesis::SynthesisGraph;
use ::resolve_base::context::ResolutionContext;
use ::shared::{Edge, EdgeKind, NodeKind, Provenance};

pub fn pascal_form_edges(_graph: &dyn SynthesisGraph, ctx: &dyn ResolutionContext) -> Vec<Edge> {
    let mut edges = Vec::new();
    for form in ctx.get_all_files() {
        let Some(unit) = unit_path(&form).filter(|unit| ctx.is_indexed_file(unit)) else {
            continue;
        };
        let file_node = |path: &str| ctx.get_nodes_in_file(path).into_iter().find(|n| n.kind == NodeKind::File);
        let (Some(form_node), Some(unit_node)) = (file_node(&form), file_node(&unit)) else {
            continue;
        };
        edges.push(Edge {
            source: unit_node.id,
            target: form_node.id,
            kind: EdgeKind::References,
            line: Some(unit_node.start_line),
            column: None,
            provenance: Some(Provenance::Heuristic),
            metadata: Some(serde_json::Map::from_iter([
                ("synthesizedBy".into(), "pascal-form".into()),
                ("registeredAt".into(), unit.into()),
            ])),
        });
    }
    edges
}

/// The unit path of a form: the fork's case-insensitive `/\.(dfm|fmx)$/i` suffix replaced by a lowercase `.pas`
/// (4fdda779:3672-3673).
fn unit_path(form: &str) -> Option<String> {
    let stem = form.len().checked_sub(4).and_then(|cut| form.get(..cut))?;
    let suffix = &form[stem.len()..];
    (suffix.eq_ignore_ascii_case(".dfm") || suffix.eq_ignore_ascii_case(".fmx")).then(|| format!("{stem}.pas"))
}

//! Delphi unit to form edges (4fdda779 callback-synthesizer.ts:3659-3688).
//!
//! A form unit `UFRMAbout.pas` owns its form definition `UFRMAbout.dfm` (VCL) or `.fmx` (FireMonkey), paired by
//! path and wired by the `{$R *.dfm}` directive rather than a `uses` clause. The edge keeps a form used only as a
//! form definition from looking orphaned, and lets an edit to the form reach its unit.

use std::collections::HashSet;

use resolve_synthesis_graph::SynthesisGraph;
use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::{Edge, EdgeKind, NodeKind, Provenance};

/// One `references` edge from each indexed `.pas` unit's file node to the file node of its same-path `.dfm` or
/// `.fmx` form (4fdda779:3666-3688).
pub fn pascal_form_edges(_graph: &dyn SynthesisGraph, ctx: &dyn ResolutionContext) -> Vec<Edge> {
    let files = ctx.get_all_files();
    let indexed: HashSet<&str> = files.iter().map(String::as_str).collect();
    let mut edges = Vec::new();
    for form in &files {
        let Some(unit) = unit_path(form).filter(|unit| indexed.contains(unit.as_str())) else {
            continue;
        };
        let file_node = |path: &str| ctx.get_nodes_in_file(path).into_iter().find(|n| n.kind == NodeKind::File);
        let (Some(form_node), Some(unit_node)) = (file_node(form), file_node(&unit)) else {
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

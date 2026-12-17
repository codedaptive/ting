//! `go_implements_edges`: the fork's go-implements pre-pass, the `implements` edges of Go's implicit interface
//! satisfaction (fork 4fdda779, callback-synthesizer.ts:1060-1131 and :1132-1482, `goImplementsEdges`; run after
//! go-method-contains at :5565-5574).

use std::collections::HashSet;

use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::{Edge, EdgeKind, Node, Provenance};

use crate::go_method_names::GoMethodNames;
use crate::go_types::{GoArities, GoTypes};
use resolve_synthesis_graph::{MAX_CALLBACKS_PER_CHANNEL, SynthesisGraph};

/// One `implements` edge, struct or defined type → interface, for each Go interface with methods and each
/// implementer whose method set (with what embedding brings) covers the interface's at fitting arities and types,
/// at most `MAX_CALLBACKS_PER_CHANNEL` per interface, in interface order. A type that covers the interface by its
/// own methods is linked as it is met in implementer order; one needing promoted methods, or an opaque outside type
/// the interface embeds, after them; one lacking only the opaque types counts when it is the sole covering type. A
/// type embedding the interface is skipped: its embedding is already the edge.
pub fn go_implements_edges(graph: &dyn SynthesisGraph, ctx: &dyn ResolutionContext) -> Vec<Edge> {
    let types = GoTypes::new(graph, ctx);
    let candidates: Vec<_> = types
        .implementers
        .iter()
        .map(|s| (s, types.method_names(&s.id)))
        .filter(|(_, have)| have.methods.len() + have.opaque.len() > 0)
        .collect();
    let mut edges = Vec::new();
    let mut seen = HashSet::new();
    for iface in &types.interfaces {
        link_interface(&types, &candidates, iface, &mut seen, &mut edges);
    }
    edges
}

/// How a candidate stands to an interface whose method names it covers.
enum Fit {
    /// Its arities or types do not fit.
    No,
    /// It embeds the interface.
    Embeds,
    /// It lacks an opaque outside type the interface embeds.
    Opaque,
    /// It needs promoted methods, or the interface embeds an opaque outside type.
    Through,
    /// Its own methods cover the interface.
    Direct,
}

/// The edges to `iface` from `candidates` (fork :1429-1480): skipped when the interface has no methods; the
/// `Direct` candidates as met, then the `Through` ones and the sole covering `Opaque` one, up to the cap.
fn link_interface(
    types: &GoTypes,
    candidates: &[(&Node, GoMethodNames)],
    iface: &Node,
    seen: &mut HashSet<String>,
    edges: &mut Vec<Edge>,
) {
    let want = types.method_names(&iface.id);
    if want.methods.len() + want.opaque.len() == 0 {
        return;
    }
    let mut added = 0;
    let mut through_embedding: Vec<&Node> = Vec::new();
    let mut wanted: Option<GoArities> = None;
    let mut covering = 0;
    let mut sole = None;
    for (s, have) in candidates {
        if added >= MAX_CALLBACKS_PER_CHANNEL {
            break;
        }
        if !have.methods.is_superset(&want.methods) {
            continue;
        }
        let wanted = wanted.get_or_insert_with(|| types.wanted_arities(&iface.id));
        match fit(types, s, have, iface, &want, wanted) {
            Fit::No => continue,
            Fit::Embeds => {}
            Fit::Opaque if covering == 0 => sole = Some(*s),
            Fit::Opaque => {}
            Fit::Through => through_embedding.push(s),
            Fit::Direct => added += link(s, iface, seen, edges),
        }
        covering += 1;
    }
    if let Some(sole) = sole.filter(|_| covering == 1 && !want.methods.is_empty()) {
        through_embedding.push(sole);
    }
    for s in through_embedding {
        if added >= MAX_CALLBACKS_PER_CHANNEL {
            break;
        }
        added += link(s, iface, seen, edges);
    }
}

/// Where a candidate whose method names cover `want` stands (fork :1459-1474).
fn fit(types: &GoTypes, s: &Node, have: &GoMethodNames, iface: &Node, want: &GoMethodNames, wanted: &GoArities) -> Fit {
    if !types.arities_fit(&s.id, wanted) || !types.types_fit(s, iface) {
        return Fit::No;
    }
    if types.embeds(&s.id).contains(&iface.id) {
        return Fit::Embeds;
    }
    if !have.opaque.is_superset(&want.opaque) {
        return Fit::Opaque;
    }
    if !want.opaque.is_empty() || (have.composite && !types.own_methods(&s.id).names.is_superset(&want.methods)) {
        return Fit::Through;
    }
    Fit::Direct
}

/// Push the edge `s` → `iface` unless this pass already made it; 1 when pushed, else 0.
fn link(s: &Node, iface: &Node, seen: &mut HashSet<String>, edges: &mut Vec<Edge>) -> usize {
    if !seen.insert(format!("{}>{}", s.id, iface.id)) {
        return 0;
    }
    edges.push(implements_edge(s, iface));
    1
}

/// The heuristic `implements` edge `s` → `iface`, at `s`'s start line, with the fork's metadata in its key order.
fn implements_edge(s: &Node, iface: &Node) -> Edge {
    Edge {
        source: s.id.clone(),
        target: iface.id.clone(),
        kind: EdgeKind::Implements,
        metadata: Some(serde_json::Map::from_iter([
            ("synthesizedBy".into(), "go-implements".into()),
            ("via".into(), iface.name.clone().into()),
            ("registeredAt".into(), format!("{}:{}", s.file_path, s.start_line).into()),
        ])),
        line: Some(s.start_line),
        column: None,
        provenance: Some(Provenance::Heuristic),
    }
}

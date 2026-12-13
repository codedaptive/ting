//! A named, language-gated synthesis pass (fork 4fdda779, callback-synthesizer.ts:5352).

use std::collections::BTreeSet;

use crate::synthesis_graph::SynthesisGraph;
use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::{Edge, Language};

/// A registry row: its name, language gate and read-only edge producer (4fdda779).
pub struct SynthPass {
    /// The fork's registry label, preserved verbatim (4fdda779).
    pub name: &'static str,
    /// Whether the indexed file languages enable the pass (4fdda779).
    pub gate: fn(&BTreeSet<Language>) -> bool,
    /// Edges to merge in registry order, without writing them (4fdda779).
    pub run: fn(&dyn SynthesisGraph, &dyn ResolutionContext) -> Vec<Edge>,
}

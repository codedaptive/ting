//! `ImpactLookup`: what `look_up_impact` read for one `impact` call, before either answer form prints it.

use ::graph::graph::symbol_lookup::DefinitionGroups;
use ::graph::graph::traversal::Subgraph;
use ::shared::FileRecord;
use ::tool_support::completeness::Completeness;

/// A symbol's definitions and their impact radii, or that it was not found. `depth` is the walk's depth (1..=10) and
/// `file` the call's `file` argument in both cases.
pub(crate) enum ImpactLookup<'a> {
    /// No definition matched the symbol.
    NotFound {
        depth: u32,
        file: Option<&'a str>,
        /// `find_all_symbols`' did-you-mean note, or empty.
        note: String,
        /// `not_found_completeness` for the symbol.
        completeness: Completeness,
    },
    /// At least one definition matched.
    Found {
        depth: u32,
        file: Option<&'a str>,
        /// `find_all_symbols`' aggregation note when several nodes matched, else empty.
        note: String,
        /// The definitions grouped by file and qualified name, narrowed by `file` when it matched any.
        grouped: DefinitionGroups,
        /// One `get_impact_radius` per definition node, in group order and each group's overload order.
        radii: Vec<Subgraph>,
        /// `impact_completeness` over every radius.
        completeness: Completeness,
        /// The records of every radius node's file (`used_records`).
        used: Vec<FileRecord>,
    },
}

//! `ReferenceResolver::create_edges`: the edges of resolved references.

use crate::reference_resolver::ReferenceResolver;
use resolve_base_model::types::ResolvedRef;
use shared_model::Edge;
use resolve_callbacks::owner_type_call_edges;
use resolve_swift_calls::swift_type_qualified_call_edges;
use resolve_swift_calls::swift_unresolved_type_member_edges;
use resolve_base_model::types::UnresolvedRef;

impl ReferenceResolver<'_> {
    /// One edge per resolved reference, plus one per `also_targets` entry sharing the kind and confidence (fork
    /// `createEdges`). The edge runs from the reference's node, at its line and column; its kind is
    /// `promote_edge_kind`'s and its metadata `edge_metadata`'s.
    pub fn create_edges(&self, resolved: &[ResolvedRef]) -> Vec<Edge> {
        resolve_gates::create_edges(self.ctx, resolved)
    }
}

impl ReferenceResolver<'_> {
    pub fn type_qualified_call_edges(&self, resolved: &[ResolvedRef]) -> Vec<Edge> {
        let mut edges = swift_type_qualified_call_edges(resolved, self.ctx, &self.swift);
        edges.extend(owner_type_call_edges(resolved, self.ctx));
        edges
    }
}

impl ReferenceResolver<'_> {
    /// The edges a run's final failures still give (the fork's `resolveAndPersist`, on the failures it parks): a Swift
    /// `Type.member()` call whose member is external links the caller to the project type with a `references` edge
    /// (`swift_unresolved_type_member_edges`). Pass `ResolutionResult::unresolved`; the caller persists the edges with
    /// `create_edges`' own.
    pub fn unresolved_type_member_edges(&self, failures: &[UnresolvedRef]) -> Vec<Edge> {
        swift_unresolved_type_member_edges(failures, self.ctx, &self.swift)
    }
}

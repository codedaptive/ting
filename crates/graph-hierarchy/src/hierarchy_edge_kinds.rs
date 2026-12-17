//! `HIERARCHY_EDGE_KINDS`: the edge kinds that make a type hierarchy.

use ::shared_model::EdgeKind;

/// `extends` and `implements`. Nothing else makes one type a subtype of another.
pub const HIERARCHY_EDGE_KINDS: [EdgeKind; 2] = [EdgeKind::Extends, EdgeKind::Implements];

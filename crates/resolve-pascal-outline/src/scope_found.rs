//! `ScopeFound`: a declaration a Pascal name reaches in scope, with how it was reached.

use resolve_base_model::types::ResolvedBy;
use shared_model::Node;

/// The declaration and the strategy and confidence its edge carries (the fork's `Found`, pascal-scope.ts:51-55).
#[derive(Debug, Clone, PartialEq)]
pub struct ScopeFound {
    pub node: Node,
    pub resolved_by: ResolvedBy,
    pub confidence: f64,
}

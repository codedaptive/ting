//! Flow identities and the indexed polymorphic family facts used by adaptive admission and body priority.
use std::collections::HashSet;
pub(crate) struct AdaptiveRoles<'a> {
    pub spine: HashSet<&'a str>,
    pub named: HashSet<&'a str>,
    pub defines: bool,
    pub sibling: bool,
}

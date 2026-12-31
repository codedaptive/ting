use super::OverrideCause;
use crate::ReferenceKey;
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReferenceOverride {
    pub hidden: ReferenceKey,
    pub causes: BTreeSet<OverrideCause>,
}

use super::OverrideCause;
use crate::EdgeKey;
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EdgeOverride {
    pub hidden: EdgeKey,
    pub causes: BTreeSet<OverrideCause>,
}

use std::collections::BTreeSet;

use crate::Revision;

pub struct LayerScope {
    pub recorded: Revision,
    pub previous: Vec<String>,
    pub held: BTreeSet<String>,
}

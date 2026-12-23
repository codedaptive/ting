use super::RequiredStep;
use crate::Revision;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequiredChain {
    Flat,
    OwnLayer,
    Layers {
        head: Revision,
        branch: Option<String>,
        steps: Vec<RequiredStep>,
    },
}

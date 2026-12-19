#[derive(Clone, PartialEq, Debug)]
pub(super) struct HiddenStamp {
    pub content: u64,
    pub chain: Vec<u64>,
}

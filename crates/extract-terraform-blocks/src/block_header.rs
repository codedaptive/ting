//! A block's "type" (its first identifier: `resource`, `variable`, `locals`, ...) and the labels after it.

pub(crate) struct BlockHeader {
    pub block_type: String,
    pub labels: Vec<String>,
}

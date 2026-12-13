//! Bounds on code blocks assembled after retrieval.
#[derive(Clone, Copy, Debug)]
pub struct BuildContextOptions {
    pub max_code_blocks: usize,
    pub max_code_block_size: usize,
    pub include_code: bool,
}

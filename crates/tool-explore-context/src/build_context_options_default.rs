//! Context code-block defaults from the pinned builder.
use crate::BuildContextOptions;
impl Default for BuildContextOptions {
    fn default() -> Self {
        Self { max_code_blocks: 5, max_code_block_size: 1500, include_code: true }
    }
}

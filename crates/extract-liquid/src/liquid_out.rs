//! `LiquidOut`: what the Liquid passes read and the result they add to.

use ::kernel::ids::NodeIdAllocator;
use ::shared_model::ExtractionResult;

/// The state of one Liquid extraction, the fork's `LiquidExtractor` fields: the file's path, its UTF-16 units and
/// line starts, its file node's id, the `updatedAt` stamp, the id allocator every node of the file shares (so a
/// second node with the same kind, name and line gets its column appended), and the result so far.
pub(crate) struct LiquidOut<'a> {
    pub(crate) file_path: &'a str,
    pub(crate) units: &'a [u16],
    pub(crate) starts: Vec<usize>,
    pub(crate) file_id: String,
    pub(crate) now: i64,
    pub(crate) ids: NodeIdAllocator,
    pub(crate) result: ExtractionResult,
}

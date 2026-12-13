//! The lines that delimit and label the sync hook's block in a hook file.

/// First line of the block.
pub(super) const MARKER_BEGIN: &str = "# >>> ccting sync hook >>>";
/// Last line of the block.
pub(super) const MARKER_END: &str = "# <<< ccting sync hook <<<";
/// Names the project root a block syncs. A block without this line names no root.
pub(super) const ROOT_PREFIX: &str = "# ccting-root: ";

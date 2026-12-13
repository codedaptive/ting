use super::{OffsetMap, ParseEncoding};
use ::tree_sitter::{Node, Point};
use std::ops::Range;

/// The layer for the walker's node positions. The walker's context holds one (`ExtractorContext::layer`) and
/// hands it to hooks inside a `WalkSource`; the walker reads every node position through it. It answers in UTF-8
/// bytes of the source the walker slices, whichever encoding the tree was parsed in.
///
/// `ExtractorContext::position` takes a row and a UTF-8 byte; both come from this layer.
#[derive(Clone, Debug)]
pub struct PositionLayer {
    pub(super) map: OffsetMap,
}

impl PositionLayer {
    pub fn new(map: OffsetMap) -> Self {
        Self { map }
    }

    /// The node's span in UTF-8 bytes of the source.
    pub fn byte_range(&self, node: Node<'_>) -> Range<usize> {
        self.start_byte(node)..self.end_byte(node)
    }

    /// The smallest node under `root` that spans `range`, given in UTF-8 bytes of the source; both ends are
    /// mapped to the tree's offsets before tree-sitter is asked.
    pub fn descendant_for_byte_range<'tree>(&self, root: Node<'tree>, range: Range<usize>) -> Option<Node<'tree>> {
        root.descendant_for_byte_range(self.map.tree_byte(range.start), self.map.tree_byte(range.end))
    }

    /// The node's end as a UTF-8 byte of the source.
    pub fn end_byte(&self, node: Node<'_>) -> usize {
        self.map.utf8_byte(node.end_byte())
    }

    /// The node's end point, its column in UTF-8 bytes from the row start.
    pub fn end_position(&self, node: Node<'_>) -> Point {
        self.map.utf8_point(node.end_position())
    }
}

/// A `Utf8` layer with empty tables: every position answers as tree-sitter reports it.
static IDENTITY: PositionLayer = PositionLayer {
    map: OffsetMap {
        encoding: ParseEncoding::Utf8,
        unit_bytes: Vec::new(),
        row_units: Vec::new(),
        row_bytes: Vec::new(),
    },
};

impl PositionLayer {
    /// The shared identity layer, for a tree parsed in UTF-8: its positions are already UTF-8 bytes.
    pub fn identity() -> &'static PositionLayer {
        &IDENTITY
    }

    /// The node's start as a UTF-8 byte of the source.
    pub fn start_byte(&self, node: Node<'_>) -> usize {
        self.map.utf8_byte(node.start_byte())
    }

    /// The node's start point, its column in UTF-8 bytes from the row start.
    pub fn start_position(&self, node: Node<'_>) -> Point {
        self.map.utf8_point(node.start_position())
    }

    /// The node's text, sliced from the UTF-8 source the tree was parsed from.
    pub fn text<'s>(&self, node: Node<'_>, source: &'s str) -> &'s str {
        &source[self.byte_range(node)]
    }
}

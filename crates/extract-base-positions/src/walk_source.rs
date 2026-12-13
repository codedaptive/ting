use super::PositionLayer;
use ::tree_sitter::{Node, Point};
use std::ops::Deref;
use std::ops::Range;

/// The source text a tree was parsed from and the layer that maps the tree's positions to UTF-8 bytes of it.
///
/// It is `Copy` and holds only references, so a hook can take it without borrowing the `ExtractorContext` it
/// came from. It derefs to the text, so code that reads the source as `&str` reads it unchanged.
#[derive(Clone, Copy, Debug)]
pub struct WalkSource<'a> {
    pub text: &'a str,
    pub layer: &'a PositionLayer,
}

impl Deref for WalkSource<'_> {
    type Target = str;

    fn deref(&self) -> &str {
        self.text
    }
}

impl WalkSource<'_> {
    /// The node's span in UTF-8 bytes of the source, read through the layer.
    pub fn byte_range(&self, node: Node<'_>) -> Range<usize> {
        self.layer.byte_range(node)
    }

    /// The smallest node under `root` that spans `range`, given in UTF-8 bytes of the source, found through
    /// the layer.
    pub fn descendant_for_byte_range<'tree>(&self, root: Node<'tree>, range: Range<usize>) -> Option<Node<'tree>> {
        self.layer.descendant_for_byte_range(root, range)
    }

    /// The node's end as a UTF-8 byte of the source, read through the layer.
    pub fn end_byte(&self, node: Node<'_>) -> usize {
        self.layer.end_byte(node)
    }

    /// The node's end point, its column in UTF-8 bytes from the row start, read through the layer.
    pub fn end_position(&self, node: Node<'_>) -> Point {
        self.layer.end_position(node)
    }
}

impl<'a> WalkSource<'a> {
    /// The node's text, sliced from the source through the layer; it borrows the text, not this value.
    pub fn node_text(&self, node: Node<'_>) -> &'a str {
        self.layer.text(node, self.text)
    }

    /// The node's start as a UTF-8 byte of the source, read through the layer.
    pub fn start_byte(&self, node: Node<'_>) -> usize {
        self.layer.start_byte(node)
    }

    /// The node's start point, its column in UTF-8 bytes from the row start, read through the layer.
    pub fn start_position(&self, node: Node<'_>) -> Point {
        self.layer.start_position(node)
    }
}

impl<'a> WalkSource<'a> {
    /// `text` over the identity layer. For a tree parsed in UTF-8 outside the walker, and for tests; never for a
    /// node of the walker's tree, whose positions only the walker's own layer reads correctly.
    pub fn utf8(text: &'a str) -> Self {
        Self {
            text,
            layer: PositionLayer::identity(),
        }
    }
}

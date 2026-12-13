//! Parse a source in a chosen encoding and return the tree with its `PositionLayer`.

use super::{OffsetMap, ParseEncoding, PositionLayer};
use ::tree_sitter::{Parser, Tree};

/// Parses `source` in the chosen encoding and returns the tree with the layer that reads its positions as UTF-8
/// bytes of `source`. `None` when the parser gives no tree.
pub fn parse_source(parser: &mut Parser, source: &str, encoding: ParseEncoding) -> Option<(Tree, PositionLayer)> {
    let tree = match encoding {
        ParseEncoding::Utf8 => parser.parse(source, None),
        ParseEncoding::Utf16 => parser.parse_utf16_le(source.encode_utf16().collect::<Vec<u16>>(), None),
    }?;
    Some((tree, PositionLayer::new(OffsetMap::new(source, encoding))))
}

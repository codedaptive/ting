use super::ParseEncoding;
use ::tree_sitter::Point;

/// Maps tree-sitter positions back to UTF-8 bytes of the parsed source.
///
/// The walker slices the UTF-8 source, but a UTF-16 parse reports bytes of the UTF-16 input, two per
/// code unit. For `Utf8` the map holds nothing and answers with the identity.
#[derive(Clone, Debug)]
pub struct OffsetMap {
    pub(super) encoding: ParseEncoding,
    /// Per UTF-16 code unit, the UTF-8 byte where that unit's character begins (a low surrogate gives its
    /// character's start); one entry more than there are units, the last being the source length.
    pub(super) unit_bytes: Vec<usize>,
    /// The UTF-16 unit index of each row start; rows split on `\n` only, as tree-sitter counts them.
    pub(super) row_units: Vec<usize>,
    /// The UTF-8 byte of each row start, one per entry of `row_units`.
    pub(super) row_bytes: Vec<usize>,
}

impl OffsetMap {
    pub fn new(source: &str, encoding: ParseEncoding) -> Self {
        let mut map = Self {
            encoding,
            unit_bytes: Vec::new(),
            row_units: Vec::new(),
            row_bytes: Vec::new(),
        };
        if encoding == ParseEncoding::Utf8 {
            return map;
        }
        map.row_units.push(0);
        map.row_bytes.push(0);
        for (byte, ch) in source.char_indices() {
            map.unit_bytes.extend(std::iter::repeat_n(byte, ch.len_utf16()));
            if ch == '\n' {
                map.row_units.push(map.unit_bytes.len());
                map.row_bytes.push(byte + 1);
            }
        }
        map.unit_bytes.push(source.len());
        map
    }

    /// The tree-sitter byte offset of a UTF-8 byte of the source, the inverse of `utf8_byte`. `Utf8` is the
    /// identity, unclamped. `Utf16` answers two bytes per code unit, at the first unit whose character starts at
    /// or after the byte (a byte inside a character rounds up to the next one); a byte at or past the end answers
    /// with two bytes per unit of the whole source.
    pub fn tree_byte(&self, utf8_byte: usize) -> usize {
        match self.encoding {
            ParseEncoding::Utf8 => utf8_byte,
            ParseEncoding::Utf16 => {
                2 * self
                    .unit_bytes
                    .partition_point(|&byte| byte < utf8_byte)
                    .min(self.unit_bytes.len() - 1)
            }
        }
    }

    /// The UTF-8 byte of the source at a tree-sitter byte offset. `Utf8` is the identity, unclamped. `Utf16`
    /// reads the code unit (two tree bytes per unit) and answers with its character's start; an offset past the
    /// end answers with the source length, the map's last entry.
    pub fn utf8_byte(&self, tree_byte: usize) -> usize {
        match self.encoding {
            ParseEncoding::Utf8 => tree_byte,
            ParseEncoding::Utf16 => self.unit_bytes[(tree_byte / 2).min(self.unit_bytes.len() - 1)],
        }
    }

    /// The tree-sitter point with its column in UTF-8 bytes from the row start. `Utf8` is the identity. `Utf16`
    /// keeps the row (both split rows on `\n`) and maps the column through the row's start unit; a row past the
    /// last is read against the last row.
    pub fn utf8_point(&self, tree_point: Point) -> Point {
        if self.encoding == ParseEncoding::Utf8 {
            return tree_point;
        }
        let row = tree_point.row.min(self.row_units.len() - 1);
        let byte = self.utf8_byte(2 * self.row_units[row] + tree_point.column);
        Point::new(tree_point.row, byte.saturating_sub(self.row_bytes[row]))
    }
}

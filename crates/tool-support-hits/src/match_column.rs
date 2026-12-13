/// Port of grep-core.ts `matchColumn`: a match's byte offset in its line measured in UTF-16 units
/// of the line's lossy decoding, where each maximal invalid byte sequence is one U+FFFD unit, as
/// `String::from_utf8_lossy` decodes it.
pub(crate) fn match_column(line: &[u8], start: usize) -> usize {
    String::from_utf8_lossy(&line[..start.min(line.len())]).encode_utf16().count()
}

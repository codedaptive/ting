use std::borrow::Cow;

/// The text ripgrep searches in a file's bytes, even with `-a`: a leading UTF-8 byte order mark
/// is dropped, a file led by a UTF-16 byte order mark (FF FE little-endian, FE FF big-endian) is
/// decoded to UTF-8, and any other file is searched as it is.
pub fn text_bytes(raw: &[u8]) -> Cow<'_, [u8]> {
    match raw {
        [0xef, 0xbb, 0xbf, rest @ ..] => Cow::Borrowed(rest),
        [0xff, 0xfe, rest @ ..] => Cow::Owned(utf16_to_utf8(rest, u16::from_le_bytes)),
        [0xfe, 0xff, rest @ ..] => Cow::Owned(utf16_to_utf8(rest, u16::from_be_bytes)),
        _ => Cow::Borrowed(raw),
    }
}

/// Lossy UTF-16 decoding as ripgrep's decoder does it: each unpaired surrogate is one U+FFFD, and
/// so is an odd trailing byte, except that it folds into a pending high surrogate's U+FFFD.
fn utf16_to_utf8(bytes: &[u8], unit: fn([u8; 2]) -> u16) -> Vec<u8> {
    let pairs = bytes.chunks_exact(2);
    let odd = !pairs.remainder().is_empty();
    let units: Vec<_> = pairs.map(|pair| unit([pair[0], pair[1]])).collect();
    let mut text: String = char::decode_utf16(units.iter().copied())
        .map(|decoded| decoded.unwrap_or(char::REPLACEMENT_CHARACTER))
        .collect();
    if odd && !units.last().is_some_and(|unit| (0xd800..=0xdbff).contains(unit)) {
        text.push(char::REPLACEMENT_CHARACTER);
    }
    text.into_bytes()
}

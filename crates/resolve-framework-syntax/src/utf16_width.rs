//! A span's width in UTF-16 units, the fork's string length, shared by Express and Spring (fork 4fdda779
//! src/resolution/frameworks/express.ts:223,261 and java.ts:267,369,473,504).

use std::ops::Range;

/// UTF-16 units in `text[range]`, 0 when the range is not a span of `text`. Measured on the original text: comment
/// blanking keeps byte offsets but turns a multibyte character into several one-unit spaces.
pub fn utf16_width(text: &str, range: Range<usize>) -> u32 {
    text.get(range).map_or(0, |span| u32::try_from(span.encode_utf16().count()).unwrap_or(u32::MAX))
}

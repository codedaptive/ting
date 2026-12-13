//! `into_text`: the blanked bytes as text.

/// The bytes as a string. Blanking only ever covers whole characters, so this is exact; a lossy conversion backs it up.
pub(super) fn into_text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}

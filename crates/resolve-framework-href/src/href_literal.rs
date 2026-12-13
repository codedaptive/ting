//! A navigation destination read from source (fork frameworks/expo-router.ts:284-295).

/// One destination: `path` without query or hash, holes kept as [`super::HOLE`]; `display` as written, holes shown as
/// `${…}`, for the edge metadata. `alternates` holds the other arms of a conditional, flat and in source order; it
/// is empty for a plain literal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HrefLiteral {
    pub path: String,
    pub display: String,
    pub alternates: Vec<HrefLiteral>,
}

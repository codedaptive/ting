//! The placeholder an interpolated `${…}` becomes inside a template-literal href (fork frameworks/expo-router.ts:170).

/// Stands in for each `${…}` of a template href, so a path keeps its static parts and a hole matches any segment.
pub const HOLE: &str = "\u{0}";

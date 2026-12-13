//! `MAX_ANCESTOR_DEPTH`: how far up the hierarchy walk goes.

/// Levels walked upward. A chain deeper than this is a generated-code artefact.
pub const MAX_ANCESTOR_DEPTH: u32 = 8;

//! `MAX_DESCENDANT_DEPTH`: how far down the hierarchy walk goes.

/// Levels walked downward. Depth, not breadth: the fan is capped separately by `MAX_DESCENDANTS`.
pub const MAX_DESCENDANT_DEPTH: u32 = 6;

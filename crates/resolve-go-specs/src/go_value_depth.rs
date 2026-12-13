//! `GO_VALUE_DEPTH`: how far the Go value reader follows one receiver.

/// How many values, fields and types one receiver is followed through (fork `GO_VALUE_DEPTH`,
/// `src/resolution/name-matcher.ts:26852-26853`): deep enough for a chain of calls through a few locals, shallow
/// enough that a cycle of declarations ends.
pub const GO_VALUE_DEPTH: u32 = 12;

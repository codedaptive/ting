//! A gated adaptive render cannot silently fall through to another mode when its section lacks room.
use tool_explore_parts::BuiltSource;
pub enum AdaptiveDecision {
    NotApplicable,
    NoRoom,
    Source(BuiltSource),
}

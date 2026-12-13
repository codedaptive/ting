//! The callback fanout bound (fork 4fdda779, callback-synthesizer.ts:57).

/// Bound heuristic fanout per channel to avoid pairing overly generic callbacks (4fdda779).
pub const MAX_CALLBACKS_PER_CHANNEL: usize = 40;

//! Bound retained detail: projects, calls/project, files/call, ranges/file, and calls/project in a read view.
//! Call-detail eviction preserves counters; evicting a project drops its counters along with its history.
pub const EXPLORE_SESSION_LIMITS: [usize; 5] = [4, 8, 24, 24, 4];

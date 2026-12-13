//! The writer lock's file name.

/// `writer.pid`: the live writer's lock (the index builder's hold on a project).
pub const WRITER_LOCK_FILE: &str = "writer.pid";

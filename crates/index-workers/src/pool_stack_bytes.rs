//! `POOL_STACK_BYTES`: the stack each extraction pool thread gets.

/// Each pool thread's stack. The kernel's stack guard turns a walk that nears the end of the stack into a `defer:`,
/// so the stack size sets how deep a file can nest before it is deferred; 8 MiB matches the main thread's on macOS
/// and Linux, so a pool thread defers a file at about the depth the main thread would.
pub(super) const POOL_STACK_BYTES: usize = 8 * 1024 * 1024;

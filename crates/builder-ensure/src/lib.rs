//! Choose an existing index, a sibling copy or a cold build for a requested root.

mod close_held_root;
mod cold_build_root;
mod discard;
mod ensure_root;
mod rehold_root;
mod seed_or_build_with;
mod seed_wait;
mod seed_worktree;
mod source;
pub use close_held_root::close_held_root;
pub use ensure_root::ensure_root;
pub use rehold_root::rehold_root;
pub use seed_worktree::seed_worktree;

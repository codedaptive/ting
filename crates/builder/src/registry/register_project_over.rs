//! Registering a root over a base after checking the base: another working copy of the same repository, whose bases
//! do not lead back to the root.
//! Proved by zit_register_project_over_refuses_base, zit_register_project_over_accepts_linked_worktree,
//! zit_seed_then_register_over_base, zit_pin_then_register_over_base and
//! zit_index_over_base_refuses_change_and_accepts_same_layer in crates/ccting/tests/sync/builder_register_project.rs.

use super::{register_project_over_with, RegisterOptions, RegisteredProject};
use crate::seed::discard_replaced_index;
use repo_state::Vcs;
use std::io;
use std::path::Path;

/// `register_project_over_with`, dropping a replaced index with `discard_replaced_index` (as `register_project`
/// does): the base is checked when the registration would record it, and refused (InvalidInput, nothing written) when
/// it is the root itself, does not exist, is not a working copy of the root's repository, or its chain of recorded
/// bases leads back to the root or holds a layer record that cannot be read.
pub fn register_project_over(
    state_dir: &Path,
    root: &Path,
    opts: &RegisterOptions,
    vcs: &dyn Vcs,
) -> io::Result<RegisteredProject> {
    register_project_over_with(state_dir, root, opts, vcs, &|root| discard_replaced_index(root, None))
}

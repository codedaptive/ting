//! Worktree maintenance against real repositories, registry files and builder service.

use std::cell::RefCell;
use std::fs;

use ::builder_registry::{judge_root, layer_path, pin_project, record_path, register_project, register_project_over, registered_project_of, sweep_worktrees, tear_down_root, RegisterOptions, TeardownVerdict};
use index_data::ProjectKind;
use ::builder_protocol::{MaintenanceReport, StepOutcome};
use ::host_lock::writer::{read_writer_lock, WRITER_LOCK_FILE};
use ccvcslib::GitVcs;
use graph_data::DEFAULT_INDEX_DIR;
use ::store_location::{database_path};
use serde_json::json;

use crate::builder_service_support::in_process;
use crate::builder_teardown_support::{guarded, Fixture};
use crate::support::git;

mod removal;
mod liveness;
mod release;

pub(crate) fn cases(cases: &mut crate::Cases) {
    removal::cases(cases);
    liveness::cases(cases);
    release::cases(cases);
}

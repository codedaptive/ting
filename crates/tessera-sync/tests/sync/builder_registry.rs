//! Project registry operations against real record files and canonical project roots.

use std::fs;
use std::path::Path;

use ::builder_registry::{
    list_registered_projects, pin_project, register_project, registered_project_of, unpin_project,
    unregister_project, judge_root, RegisterOptions, TeardownVerdict,
};
use crate::support::{git, temp_tree};

fn root_string(root: &Path) -> String {
    fs::canonicalize(root).unwrap().to_string_lossy().into_owned()
}

mod records;
mod flags;

pub(crate) fn cases(cases: &mut crate::Cases) {
    records::cases(cases);
    flags::cases(cases);
}

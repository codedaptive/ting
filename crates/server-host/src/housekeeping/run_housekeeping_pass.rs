use ::server_core::projects::OpenProjects;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

pub fn run_housekeeping_pass(projects: &OpenProjects, state_dir: Option<&Path>, after_pass: Option<&dyn Fn()>) {
    for (root, key) in projects.held_folders() {
        let key = key.as_deref();
        if !root.exists() || (index_file_missing(&root, key) && !own_generation_is_current(state_dir, &root, key)) {
            release_row(projects, &root, key);
        }
    }
    if let Some(after_pass) = after_pass {
        let _ = catch_unwind(AssertUnwindSafe(after_pass));
    }
}

fn index_file_missing(root: &Path, key: Option<&str>) -> bool {
    let database = match key {
        None => ::store::location::database_path(root),
        Some(folder) => ::store::location::database_path_in(root, Some(folder)),
    };
    !database.exists()
}

fn own_generation_is_current(state_dir: Option<&Path>, root: &Path, key: Option<&str>) -> bool {
    state_dir.is_some_and(|state| matches!(::builder::open_own_layer(state, root, key), Some(Ok(_))))
}

fn release_row(projects: &OpenProjects, root: &Path, key: Option<&str>) {
    match key {
        None => projects.release(root),
        Some(folder) => projects.release_in(root, Some(folder)),
    };
}

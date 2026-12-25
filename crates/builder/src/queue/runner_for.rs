use std::path::Path;

use super::lane_of::lane_of;
use super::{Runner, MAINTENANCE_ROOT};
use crate::registry::{own_layer_folder, project_layer_of, registered_project_of};
use ::repo_state::git_common_dir;
use ::shared::git::default_vcs;

pub(super) fn runner_for(state_dir: &Path, root: &str, folder: Option<&str>, cached: Option<String>) -> (Runner, Option<String>) {
    let runner = |repo, layered| Runner {
        repo,
        lane: lane_of(layered),
        root: root.into(),
        folder: folder.map(str::to_owned),
    };
    if root == MAINTENANCE_ROOT {
        return (runner(root.into(), false), None);
    }
    let path = Path::new(root);
    let vcs = default_vcs();
    let repo = cached.unwrap_or_else(|| {
        registered_project_of(state_dir, path)
            .and_then(|project| project.common_dir)
            .or_else(|| git_common_dir(&vcs, path).map(|dir| dir.to_string_lossy().into_owned()))
            .unwrap_or_else(|| root.to_owned())
    });
    if own_layer_folder(&vcs, path) {
        return (runner(repo, true), None);
    }
    let base = project_layer_of(state_dir, path).map(|layer| layer.base);
    (runner(repo, base.is_some()), base)
}

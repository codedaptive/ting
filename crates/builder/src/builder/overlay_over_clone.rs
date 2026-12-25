use super::service_shared::ServiceShared;
use crate::folder::{index_folder, LiveHandle};
use crate::registry::{
    project_layer_of, register_project_over_with, registered_project_of, ProjectKind, ProjectLayer, RegisterOptions,
};
use ::repo_state::{git_worktree_root, list_git_worktrees};
use ::shared::git::{canonical_path, default_vcs, git_common_dir};
use ::store::location::database_path_in;
use ::store::{Store, StoreError};
use std::path::Path;

pub(super) fn overlay_over_clone(shared: &ServiceShared, root: &Path, folder: Option<&str>) -> Option<ProjectLayer> {
    let state_dir = &shared.options.state_dir;
    let vcs = default_vcs();
    let worktree = git_worktree_root(&vcs, root).filter(|worktree| *worktree == canonical_path(root))?;
    let entries = list_git_worktrees(&vcs, &worktree)?;
    let base = &entries.first()?.path;
    if base == &worktree {
        return None;
    }
    let db = database_path_in(base, index_folder(folder).as_deref());
    if !db.is_file()
        || project_layer_of(state_dir, base).is_some_and(|layer| layer.kind == ProjectKind::Overlay)
    {
        return None;
    }
    {
        let _live = LiveHandle::open(&db, "an overlay clone read");
        if matches!(Store::open_reader(&db), Err(StoreError::OverlayNeedsBase { .. })) {
            return None;
        }
    }
    let opts = RegisterOptions {
        kind: Some(ProjectKind::Overlay),
        base: Some(canonical_path(base).to_string_lossy().into_owned()),
        common_dir: registered_project_of(state_dir, root)
            .and_then(|rec| rec.common_dir)
            .or_else(|| git_common_dir(root).map(|dir| dir.to_string_lossy().into_owned())),
        ..Default::default()
    };
    if let Err(error) = register_project_over_with(state_dir, root, &opts, &vcs, &|_| Ok(())) {
        shared.log(&format!("{}: could not register overlay: {error}", root.display()));
        return None;
    }
    shared.log(&format!("{}: registered as an overlay over {}", root.display(), base.display()));
    project_layer_of(state_dir, root)
}

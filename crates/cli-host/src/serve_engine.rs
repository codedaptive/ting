use ::server_host::builder::ProjectBuilder;
use ::server_host::engine::Engine;
use ::server_host::pinned_open::root_is_pinned;
use ::server_core::deadline::{resolve_status_deadline, STATUS_DEADLINE_ENV};
use super::open_status_over_chain::open_status_over_chain;
use ::server_core::projects::OpenProjects;
use ::server_core::projects::ProjectOpener;
use ::server_core::protocol::ToolRegistry;
use super::open_project_over_chain::open_project_over_chain_with_files;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

pub(super) fn serve_engine(
    files: Arc<dyn ::shared::FileSource>,
    registry: impl Into<Arc<ToolRegistry>>,
    idle: Option<Duration>,
    builder: Option<Arc<dyn ProjectBuilder>>,
    state_dir: &Path,
) -> Engine {
    let over: Arc<dyn Fn(&Path) -> Option<usize> + Send + Sync> =
        Arc::new(|p| ::repo_state::lineage_over_ceiling(&::shared::git::default_vcs(), p));
    let gate = {
        let over = over.clone();
        move |root: &Path| match over(root) {
            Some(levels) => Err(::server_core::protocol::lineage_guidance(root, levels)),
            None => Ok(()),
        }
    };
    let state = state_dir.to_path_buf();
    let check = gate.clone();
    let opener_files = files.clone();
    let opener: ProjectOpener = Arc::new(move |root: &Path| {
        check(root)?;
        open_project_over_chain_with_files(opener_files.clone(), &state, root, None)
    });
    let state = state_dir.to_path_buf();
    let check = gate.clone();
    let projects = OpenProjects::new(opener, idle).with_opener_in(Arc::new(move |root: &Path, name: &str| {
        check(root)?;
        open_project_over_chain_with_files(files.clone(), &state, root, Some(name))
    }));
    let state = state_dir.to_path_buf();
    let projects = projects.with_built_check(Arc::new(move |root, folder| {
        ::server_core::anchor::index_built_in(Some(&state), root, folder)
    }));
    let state = state_dir.to_path_buf();
    let projects = projects.with_status_built_check(Arc::new(move |root, folder| {
        ::server_core::anchor::status_index_built_in(Some(&state), root, folder)
    }));
    let state = state_dir.to_path_buf();
    let check = gate.clone();
    let projects = projects.with_index_reader(Arc::new(move |root: &Path, folder: Option<&str>| {
        check(root)?;
        ::builder::open_layer_base(&state, root, folder).map_err(|e| e.to_string())
    }));
    let state = state_dir.to_path_buf();
    let projects = projects
        .with_status_read_bound(resolve_status_deadline(std::env::var(STATUS_DEADLINE_ENV).ok().as_deref()))
        .with_status_opener(Arc::new(move |root, folder| {
            gate(root)?;
            Ok(Arc::new(open_status_over_chain(&state, root, folder)?))
        }));
    let state = state_dir.to_path_buf();
    let projects = projects.with_status_registry(Arc::new(move || {
        ::store::registry::Registry::read_only_state(&state).ok().flatten()
    }));
    let state = state_dir.to_path_buf();
    projects.set_pin_check(Arc::new(move |root: &Path| root_is_pinned(&state, root)));
    let vcs_root: Arc<dyn Fn(&Path) -> Option<PathBuf> + Send + Sync> =
        Arc::new(|p| ::shared::git::working_copy_root(&::shared::git::default_vcs(), p));
    let Some(builder) = builder else {
        return Engine::new(registry, projects)
            .with_lineage_check(over.clone())
            .with_vcs_root(vcs_root)
            .with_savings_dir(state_dir.to_path_buf());
    };
    let releaser = builder.clone();
    let projects = projects.with_release_hook_in(Arc::new(move |root: &Path, folder: Option<&str>| {
        releaser.release_in(root, folder)
    }));
    Engine::new(registry, projects)
        .with_lineage_check(over.clone())
        .with_vcs_root(vcs_root)
        .with_savings_dir(state_dir.to_path_buf())
        .with_builder(builder)
}

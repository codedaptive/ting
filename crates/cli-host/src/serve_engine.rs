use super::base_files_stamp::base_files_stamp;
use super::start_layer_catch_ups::start_layer_catch_ups;
use ::builder::read_layer_currency_in;
use ::builder::registry::project_layer_of;
use ::index::overlay::OverlayCurrency;
use ::server_host::builder::ProjectBuilder;
use ::server_host::engine::Engine;
use ::server_host::overlay::layer_bases;
use ::server_host::pinned_open::root_is_pinned;
use ::server_core::deadline::{resolve_status_deadline, STATUS_DEADLINE_ENV};
use ::server_core::projects::{open_status_project, OpenProjects};
use ::server_core::projects::ProjectOpener;
use ::server_core::protocol::ToolRegistry;
use ::tool_support::project::{open_indexed_project_over, open_indexed_project_over_in};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

pub(super) fn serve_engine(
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
    let check = gate.clone();
    let state = state_dir.to_path_buf();
    let opener: ProjectOpener = Arc::new(move |root: &Path| {
        check(root)?;
        open_indexed_project_over(root, &layer_bases(root, |at| project_layer_of(&state, at)))
    });
    let state = state_dir.to_path_buf();
    let check = gate.clone();
    let projects = OpenProjects::new(opener, idle).with_opener_in(Arc::new(move |root: &Path, name: &str| {
        check(root)?;
        open_indexed_project_over_in(root, &layer_bases(root, |at| project_layer_of(&state, at)), Some(name))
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
            Ok(Arc::new(open_status_project(
                root,
                &layer_bases(root, |at| project_layer_of(&state, at)),
                folder,
                Some(&::search::search::corpus::search_sidecar_path),
            )?))
        }));
    let state = state_dir.to_path_buf();
    let projects = projects.with_project_stamp(Arc::new(move |root, key| {
        base_files_stamp(&layer_bases(root, |at| project_layer_of(&state, at)), key)
    }));
    let state = state_dir.to_path_buf();
    projects.set_pin_check(Arc::new(move |root: &Path| root_is_pinned(&state, root)));
    let Some(builder) = builder else {
        return Engine::new(registry, projects)
            .with_lineage_check(over.clone())
            .with_savings_dir(state_dir.to_path_buf());
    };
    let releaser = builder.clone();
    let catcher = builder.clone();
    let state = state_dir.to_path_buf();
    let projects = projects
        .with_release_hook_in(Arc::new(move |root: &Path, folder: Option<&str>| releaser.release_in(root, folder)))
        .with_open_hook(Arc::new(move |root: &Path, folder: Option<&str>| {
            let bases = layer_bases(root, |at| project_layer_of(&state, at));
            let is_stale = |layer: &Path| {
                matches!(read_layer_currency_in(&state, layer, folder), Ok(Some(c)) if c != OverlayCurrency::Current)
            };
            start_layer_catch_ups(root, &bases, is_stale, |layer| {
                let _ = catcher.catch_up_start(layer, folder);
            });
        }));
    Engine::new(registry, projects)
        .with_lineage_check(over.clone())
        .with_savings_dir(state_dir.to_path_buf())
        .with_builder(builder)
}

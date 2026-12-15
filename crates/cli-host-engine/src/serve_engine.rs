//! The engine `serve` serves from.

use cli_host_layers::{catch_up_layers, layer_bases};
use builder_layers::read_layer_currency;
use builder_protocol::CatchUpOutcome;
use ::builder_registry::project_layer_of;
use ::index_overlay::OverlayCurrency;
use ::server_builder_api::ProjectBuilder;
use ::server_host_session::engine::Engine;
use ::server_host_pinned::pinned_open::root_is_pinned;
use ::server_core_projects::projects::OpenProjects;
use ::server_core_projects::projects::ProjectOpener;
use ::server_core_tools::protocol::ToolRegistry;
use ::tool_support_checkpoint::resolve_fresh_timeout_ms;
use tool_support_project::{open_indexed_project_over, open_indexed_project_over_in};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

/// An engine serving `registry` whose table opens each project from its index and closes one unused for `idle`.
/// In the server's own data folder a root opens over its registered base stack (`layer_bases` on the layer records
/// of `state_dir`, opened by the tools lane's `open_indexed_project_over`; a root with no overlay record opens as a
/// plain index); in another folder a request names it opens over the same stack with every layer's index in that
/// folder (`open_indexed_project_over_in`, server spec rule 39: a layer with no index there is refused as no index).
/// The table's pin check is `root_is_pinned` on the registry of `state_dir`, so the idle close keeps a pinned root:
/// the fork's `trimProjects` skips a pinned root with no mode gate (4fdda779 `src/mcp/tools.ts:3059`,
/// `if (!this.closing && pinned(root)) continue;`). With `builder`, the call gate asks it to `ensure` when disk,
/// open-handle, hold, seed or rebuild checks require it; before each open of a root the table does not hold in the
/// server's own folder, outside the table's lock, it is asked to catch up each stale layer of the root's stack
/// within the `fresh` wait's bound (`CCTING_FRESH_TIMEOUT_MS`; server spec rules 11 and 36), and a layer still
/// behind is opened anyway; and every root whose row the table lets go of is released from it in that row's folder
/// (`release_in` with the row's folder key, None for the server's own), so the root's holds in other folders stay.
/// Stopping it stays with the caller, once the engine has shut down. None (no
/// `builder_program` in the environment, as in `ServeEnv::from_process` and tests): no builder, and the engine
/// answers from whatever indexes exist.
pub fn serve_engine(
    registry: impl Into<Arc<ToolRegistry>>,
    idle: Option<Duration>,
    builder: Option<Arc<dyn ProjectBuilder<watch_sync_errors::WatchSyncError, tool_protocol::PathsSync>>>,
    state_dir: &Path,
) -> Engine {
    let state = state_dir.to_path_buf();
    let opener: ProjectOpener = Arc::new(move |root: &Path| {
        open_indexed_project_over(root, &bases_in(&state, root))
    });
    let state = state_dir.to_path_buf();
    let projects = OpenProjects::new(opener, idle).with_opener_in(Arc::new(move |root: &Path, name: &str| {
        open_indexed_project_over_in(root, &bases_in(&state, root), Some(name))
    }));
    let state = state_dir.to_path_buf();
    projects.set_pin_check(Arc::new(move |root: &Path| root_is_pinned(&state, root)));
    let Some(builder) = builder else {
        return Engine::new(registry, projects);
    };
    let releaser = builder.clone();
    let catcher = builder.clone();
    let state = state_dir.to_path_buf();
    let projects = projects
        .with_release_hook_in(Arc::new(move |root: &Path, folder: Option<&str>| releaser.release_in(root, folder)))
        .with_open_hook(Arc::new(move |root: &Path| {
            let bases = bases_in(&state, root);
            let is_stale = |layer: &Path| {
                matches!(read_layer_currency(&state, layer), Ok(Some(c)) if c != OverlayCurrency::Current)
            };
            let bound = resolve_fresh_timeout_ms(std::env::var("CCTING_FRESH_TIMEOUT_MS").ok().as_deref());
            let catch_up = |layer: &Path, left: Duration| {
                matches!(catcher.catch_up_layer(layer, left), Some(Ok(CatchUpOutcome::CaughtUp)))
            };
            catch_up_layers(root, &bases, is_stale, catch_up, Duration::from_millis(bound));
        }));
    Engine::new(registry, projects).with_builder(builder)
}

/// Read only the layer kind and base path for each step of the walk.
fn bases_in(state: &Path, root: &Path) -> Vec<std::path::PathBuf> {
    layer_bases(root, |at| project_layer_of(state, at).map(|layer| (layer.kind, layer.base)))
}

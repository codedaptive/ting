use super::cli_root::CliRoot;
use crate::builder::ProjectEnsureOutcome;
use crate::engine::Engine;
use ::server_core::projects::folder_key;
use ::server_core::protocol::QueuePlace;
use ::shared::git::canonical_path;
use ::store::location::{database_path_in, has_schemaless_db_in};
use std::path::Path;

pub(super) fn first_call_own_layer(
    engine: &Engine,
    start: &Path,
    folder: Option<&str>,
    ensure: bool,
) -> CliRoot {
    let Some(builder) = engine.builder.as_deref() else {
        return CliRoot::Missing;
    };
    let vcs_root = engine.vcs_root(start);
    if vcs_root.as_deref().is_some_and(|root| canonical_path(start) != canonical_path(root)) {
        return CliRoot::Missing;
    }
    let key = folder_key(start, folder);
    if let Some(QueuePlace::Queued { .. } | QueuePlace::Running) = builder.queue_place_in(start, key.as_deref(), ensure) {
        return CliRoot::Building(start.to_path_buf());
    }
    if !ensure
        || vcs_root.is_none()
        || (database_path_in(start, folder).exists() && !has_schemaless_db_in(start, folder))
    {
        return CliRoot::Missing;
    }
    match builder.ensure_in(start, start, key.as_deref()) {
        ProjectEnsureOutcome::Building { root } | ProjectEnsureOutcome::Ready { root } => CliRoot::Building(root),
        ProjectEnsureOutcome::OverCeiling { root, levels } => CliRoot::OverCeiling(root, levels),
        ProjectEnsureOutcome::None { .. } => CliRoot::Missing,
    }
}

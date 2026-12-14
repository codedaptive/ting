//! `stamp_module_config_snapshot`: record the module-config files a cold build resolved by.

use std::path::Path;

use ::resolve_base_snapshot::{resolved_module_config_snapshot, MODULE_CONFIG_METADATA_KEY};
use ::resolve_base_store::StoreContext;
use graph_api::ProjectGraph;

/// A successful cold build's module-config stamp, written after resolution (fork `4fdda779`, `src/index.ts`:1020-1025,
/// called at :900): `resolved_module_config_snapshot` with the snapshot stored under `MODULE_CONFIG_METADATA_KEY` as
/// the previous one, so the stamp holds the pre-resolution keys, the stored keys, the nested tsconfig or jsconfig files
/// (with their `extends` chains) the nearest-config walk reads, and each `go.mod` with a `module` directive that the Go
/// module walk stops at. The pre-resolution keys are the root `tsconfig.json`, `jsconfig.json`, `tsconfig.base.json`,
/// `go.mod` and `Cargo.toml` (each keyed present or `absent`); the five compilation-database paths
/// `compile_commands.json`, `build/compile_commands.json`, `cmake-build-debug/compile_commands.json`,
/// `cmake-build-release/compile_commands.json` and `out/compile_commands.json`; the files the root alias loader reads
/// (its `extends` chain, inside the root or outside it); and the `Cargo.toml` of each member directory
/// `read_cargo_crate_map` returns. A later sync's `module_config_step` compares against it; an index whose root has a
/// `go.mod` but whose stored snapshot lacks that key re-resolves Go once on its next resolving sync (accepted, as the
/// fork does). A stored snapshot without a `Cargo.toml` key does not re-resolve anything for Cargo manifests or
/// compilation databases: `changed_module_configs` skips them then. Advisory: a failed read of the stored snapshot
/// counts as none (the fork's try block skips the stamp instead). The stamp goes to `write`, once, with
/// `MODULE_CONFIG_METADATA_KEY`; the cold build collects it into its finishing write (`finish_index_build`).
pub(crate) fn stamp_module_config_snapshot(store: &dyn ProjectGraph, root: &Path, write: &mut dyn FnMut(&str, &str)) {
    let stored = store.metadata(MODULE_CONFIG_METADATA_KEY).ok().flatten();
    write(
        MODULE_CONFIG_METADATA_KEY,
        &resolved_module_config_snapshot(&StoreContext::new(store, root), stored.as_deref()),
    );
}

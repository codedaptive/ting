//! `module_config_snapshot`: the module-config files as the project holds them now.

use std::cell::RefCell;
use std::collections::BTreeSet;

use super::config_file_digest;
use super::parse_module_config_snapshot::parse_module_config_snapshot;
use super::recording_context::RecordingContext;
use resolve_base_cargo::read_cargo_crate_map;
use resolve_base_model::context::ResolutionContext;
use resolve_base_aliases::load_project_aliases;
use resolve_base_paths::join_path;
use resolve_base_config::CPP_COMPILE_DB_FILES;

/// The root module-config files, keyed present or not so one that appears is seen: the tsconfig and jsconfig names the
/// alias loader looks for, the Go module file and the root Cargo manifest. `module_config_snapshot` keys
/// `CPP_COMPILE_DB_FILES` alongside them; together they are the fork's `MODULE_CONFIG_ROOT_FILES` (fork 4fdda779
/// src/resolution/index.ts:256).
const ROOT_FILES: [&str; 5] = ["tsconfig.json", "jsconfig.json", "tsconfig.base.json", "go.mod", "Cargo.toml"];

/// The snapshot to store with the index (fork 4fdda779 src/resolution/index.ts:3368-3379, :278-288), as compact JSON
/// sorted by key. Its keys are `ROOT_FILES` and `CPP_COMPILE_DB_FILES`, every file `load_project_aliases(ctx, "")`
/// reads (the `extends` chain, inside the root or outside it), the `Cargo.toml` of each Cargo workspace member
/// `read_cargo_crate_map` names (the fork's `readCargoCrates`, :3381-3388; the fork rereads the members only when the
/// tree moved or `previous` has no `Cargo.toml` key, and the context has no tree-moved signal, so this reads them every
/// time), and every key of `previous`, so a config this call did not reach still counts; a nested `go.mod` is keyed
/// only that way, since `resolved_module_config_snapshot` alone walks the Go modules. Each key's entry is
/// `config_file_digest` of the file's path, its text and the project root, or `absent` when `ctx` cannot read it.
pub fn module_config_snapshot(ctx: &dyn ResolutionContext, previous: Option<&str>) -> String {
    let recording = RecordingContext {
        inner: ctx,
        read: RefCell::new(BTreeSet::new()),
    };
    // Only the files the loader reads matter here, not the aliases it returns.
    load_project_aliases(&recording, "");
    let mut files = recording.read.into_inner();
    files.extend(ROOT_FILES.iter().chain(&CPP_COMPILE_DB_FILES).map(|name| name.to_string()));
    files.extend(read_cargo_crate_map(ctx).into_iter().map(|(_, dir)| join_path(&dir, "Cargo.toml")));
    files.extend(parse_module_config_snapshot(previous).into_keys());
    let root = ctx.project_root();
    let entries: serde_json::Map<String, serde_json::Value> = files
        .into_iter()
        .map(|rel| {
            let entry = ctx.read_file(&rel).map_or_else(
                || "absent".to_string(),
                |text| config_file_digest(&rel, &text, root.as_deref()),
            );
            (rel, serde_json::Value::String(entry))
        })
        .collect();
    serde_json::Value::Object(entries).to_string()
}

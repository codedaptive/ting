//! `module_config_snapshot`: the module-config files as the project holds them now.

use std::cell::RefCell;
use std::collections::BTreeSet;

use super::config_file_entry;
use super::parse_module_config_snapshot::parse_module_config_snapshot;
use super::recording_context::RecordingContext;
use crate::cargo_manifest::read_cargo_crate_map;
use crate::context::ResolutionContext;
use crate::path_aliases::load_project_aliases;
use crate::paths::join_path;
use crate::project_config::CPP_COMPILE_DB_FILES;

/// The root module-config files, keyed present or not so one that appears is seen: the tsconfig and jsconfig names the
/// alias loader looks for, the Go module file and the root Cargo manifest. `module_config_snapshot` keys
/// `CPP_COMPILE_DB_FILES` alongside them; together they are the fork's `MODULE_CONFIG_ROOT_FILES` (fork 4fdda779
/// src/resolution/index.ts:256).
const ROOT_FILES: [&str; 5] = ["tsconfig.json", "jsconfig.json", "tsconfig.base.json", "go.mod", "Cargo.toml"];

pub fn module_config_snapshot(ctx: &dyn ResolutionContext, previous: Option<&str>) -> String {
    let recording = RecordingContext {
        inner: ctx,
        read: RefCell::new(BTreeSet::new()),
    };
    load_project_aliases(&recording, "");
    let mut files = recording.read.into_inner();
    files.extend(ROOT_FILES.iter().chain(&CPP_COMPILE_DB_FILES).map(|name| name.to_string()));
    files.extend(read_cargo_crate_map(ctx).into_iter().map(|(_, dir)| join_path(&dir, "Cargo.toml")));
    files.extend(parse_module_config_snapshot(previous).into_keys());
    let entries: serde_json::Map<String, serde_json::Value> = files
        .into_iter()
        .map(|rel| {
            let entry = config_file_entry(ctx, &rel);
            (rel, serde_json::Value::String(entry))
        })
        .collect();
    serde_json::Value::Object(entries).to_string()
}

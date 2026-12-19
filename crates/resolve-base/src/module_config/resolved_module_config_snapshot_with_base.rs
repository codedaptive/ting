use std::cell::RefCell;
use std::collections::{BTreeSet, HashSet};

use super::config_file_digest;
use super::go_mod_walk_end::GoModWalkEnd;
use super::parse_module_config_snapshot::parse_module_config_snapshot;
use super::recording_context::RecordingContext;
use super::walk_to_go_module::walk_to_go_module;
use crate::context::ResolutionContext;
use crate::path_aliases::load_project_aliases;
use crate::paths::{dir_of, join_path};

pub fn resolved_module_config_snapshot_with_base(
    ctx: &dyn ResolutionContext,
    base_snapshot: &str,
) -> String {
    let mut entries = parse_module_config_snapshot(Some(base_snapshot));
    let root = ctx.project_root();
    for rel in nested_tsconfig_reads(ctx).into_iter().chain(go_mod_keys(ctx)) {
        if !entries.contains_key(&rel) {
            let entry = ctx.read_file(&rel).map_or_else(
                || "absent".to_string(),
                |text| config_file_digest(&rel, &text, root.as_deref()),
            );
            entries.insert(rel, entry);
        }
    }
    serde_json::to_string(&entries).unwrap_or_default()
}

fn nested_tsconfig_reads(ctx: &dyn ResolutionContext) -> BTreeSet<String> {
    let recording = RecordingContext {
        inner: ctx,
        read: RefCell::new(BTreeSet::new()),
    };
    let files = ctx.get_all_files();
    let mut visited = HashSet::new();
    for file in &files {
        let mut dir = dir_of(file);
        while !dir.is_empty() && visited.insert(dir) {
            if ["tsconfig.json", "jsconfig.json"]
                .iter()
                .any(|name| ctx.file_exists(&join_path(dir, name)))
                && load_project_aliases(&recording, dir).is_some()
            {
                break;
            }
            dir = dir_of(dir);
        }
    }
    recording.read.into_inner()
}

fn go_mod_keys(ctx: &dyn ResolutionContext) -> BTreeSet<String> {
    let files = ctx.get_all_files();
    let starts = std::iter::once("").chain(files.iter().filter(|f| f.ends_with(".go")).map(|f| dir_of(f)));
    let mut keys = BTreeSet::new();
    let mut visited = HashSet::new();
    for start in starts {
        let (end, walked) = walk_to_go_module(ctx, start, |dir| visited.contains(dir));
        visited.extend(walked);
        if let GoModWalkEnd::Found { dir, .. } = end {
            keys.insert(join_path(dir, "go.mod"));
        }
    }
    keys
}

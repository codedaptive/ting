//! `load_effective_options`: a config with its `extends` chain folded in.

use std::collections::BTreeSet;

use super::effective_options::EffectiveOptions;
use super::resolve_extends_target::resolve_extends_target;
use resolve_base_model::context::ResolutionContext;
use resolve_base_jsonc::read_jsonc_file;
use resolve_base_jsonc::OrderedJson;
use resolve_base_paths::dir_of;
use resolve_base_paths::join_path;

/// Guards against a pathological chain; real ones are 1-3 deep.
const MAX_EXTENDS_DEPTH: usize = 32;

fn extends_list(raw: &OrderedJson) -> Vec<String> {
    match raw.get("extends") {
        Some(OrderedJson::String(one)) => vec![one.clone()],
        Some(OrderedJson::Array(many)) => many
            .iter()
            .filter_map(|v| v.as_str().map(String::from))
            .collect(),
        _ => Vec::new(),
    }
}

/// The `paths` object as patterns with their string targets, in file order (a target list that is not a list reads
/// as empty).
fn paths_of(options: &OrderedJson) -> Option<Vec<(String, Vec<String>)>> {
    let entries = options.get("paths")?.entries()?;
    let strings = |v: &OrderedJson| {
        v.as_array()
            .unwrap_or_default()
            .iter()
            .filter_map(|t| t.as_str().map(String::from))
            .collect()
    };
    Some(
        entries
            .iter()
            .map(|(pattern, targets)| (pattern.clone(), strings(targets)))
            .collect(),
    )
}

/// Reads the config at `file` and folds its `extends` chain into one set of options: parents first, the nearest config
/// winning (tsc replaces `paths` wholesale). `baseUrl` and `paths` are relative to the file that declared them. A
/// cycle or a chain past `MAX_EXTENDS_DEPTH` gives `None`; `stack` holds the configs being resolved.
pub(super) fn load_effective_options(
    ctx: &dyn ResolutionContext,
    file: &str,
    stack: &mut BTreeSet<String>,
    depth: usize,
) -> Option<EffectiveOptions> {
    if stack.contains(file) || depth > MAX_EXTENDS_DEPTH {
        return None;
    }
    let raw = read_jsonc_file(ctx, file)?;
    stack.insert(file.to_string());
    let dir = dir_of(file);
    let mut effective = EffectiveOptions::default();
    for spec in extends_list(&raw) {
        let Some(target) = resolve_extends_target(ctx, &spec, dir) else {
            continue;
        };
        let Some(inherited) = load_effective_options(ctx, &target, stack, depth + 1) else {
            continue;
        };
        if inherited.base_url.is_some() {
            effective.base_url = inherited.base_url;
        }
        if inherited.paths.is_some() {
            effective.paths = inherited.paths;
            effective.paths_dir = inherited.paths_dir;
        }
    }
    stack.remove(file);
    if let Some(options) = raw.get("compilerOptions") {
        if let Some(base_url) = options.get("baseUrl").and_then(OrderedJson::as_str) {
            effective.base_url = Some(join_path(dir, base_url));
        }
        if let Some(paths) = paths_of(options) {
            effective.paths = Some(paths);
            effective.paths_dir = Some(dir.to_string());
        }
    }
    Some(effective)
}

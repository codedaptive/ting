//! `load_project_aliases`: the aliases of the config in a directory.

use std::collections::BTreeSet;

use super::alias_map::AliasMap;
use super::load_effective_options::load_effective_options;
use super::split_wildcard::split_wildcard;
use resolve_base_model::context::ResolutionContext;
use resolve_base_paths::join_path;

/// `tsconfig.base.json` comes last on purpose: a root `tsconfig.json` stays authoritative and reaches the base through
/// `extends`; the fallback is for Nx layouts where that never happens.
const CONFIG_NAMES: [&str; 3] = ["tsconfig.json", "jsconfig.json", "tsconfig.base.json"];

/// Loads the aliases of the tsconfig/jsconfig in `dir` (project-relative, `""` for the root): `paths` and `baseUrl`
/// with `extends` folded in. The first readable config is remembered, but a later one that has `paths` wins: a config
/// that contributes no aliases must not shadow one that does. `None` when there is no config, or it has neither
/// usable `paths` nor a `baseUrl`. With no `baseUrl`, `paths` targets are rooted at the config that declared them.
pub fn load_project_aliases(ctx: &dyn ResolutionContext, dir: &str) -> Option<AliasMap> {
    let mut effective = None;
    for name in CONFIG_NAMES {
        let file = join_path(dir, name);
        if !ctx.file_exists(&file) {
            continue;
        }
        let Some(options) = load_effective_options(ctx, &file, &mut BTreeSet::new(), 0) else {
            continue;
        };
        let has_paths = options.paths.is_some();
        if effective.is_none() || has_paths {
            effective = Some(options);
        }
        if has_paths {
            break;
        }
    }
    let effective = effective?;
    let declares_base_url = effective.base_url.is_some();
    let base_url = effective
        .base_url
        .or(effective.paths_dir)
        .unwrap_or_else(|| dir.to_string());
    let mut patterns: Vec<_> = effective
        .paths
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(pattern, targets)| {
            (!targets.is_empty()).then(|| split_wildcard(&pattern, targets))
        })
        .collect();
    if patterns.is_empty() && !declares_base_url {
        return None;
    }
    patterns.sort_by(|a, b| {
        b.prefix
            .len()
            .cmp(&a.prefix.len())
            .then(a.has_wildcard.cmp(&b.has_wildcard))
    });
    Some(AliasMap {
        base_url,
        declares_base_url,
        patterns,
        project_root: ctx.project_root(),
    })
}

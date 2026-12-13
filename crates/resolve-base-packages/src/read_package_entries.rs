//! `read_package_entries`: the entries a package's package.json declares.

use super::exported_targets::export_targets;
use super::package_entries::PackageEntries;
use super::exported_targets::package_target;
use resolve_base_model::context::ResolutionContext;
use resolve_base_jsonc::read_jsonc_file;
use resolve_base_jsonc::OrderedJson;
use resolve_base_paths::join_path;

/// The package.json fields an importer of the package root reaches without `exports`, best first.
const MAIN_FIELDS: [&str; 5] = ["source", "module", "main", "types", "typings"];

fn unique(targets: impl Iterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in targets {
        if !out.contains(&t) {
            out.push(t);
        }
    }
    out
}

fn exports_map(exports: &OrderedJson, dir: &str) -> Vec<(String, Vec<String>)> {
    let subpaths = exports
        .entries()
        .filter(|e| e.iter().any(|(k, _)| k.starts_with('.')));
    let entries: Vec<(&str, &OrderedJson)> = match subpaths {
        Some(all) => all
            .iter()
            .filter(|(k, _)| k.starts_with('.'))
            .map(|(k, v)| (k.as_str(), v))
            .collect(),
        None => vec![(".", exports)],
    };
    let inside = |t: String| package_target(dir, &t);
    entries
        .into_iter()
        .map(|(key, value)| {
            (
                key.to_string(),
                unique(export_targets(value).into_iter().filter_map(inside)),
            )
        })
        .collect()
}

/// Reads `<dir>/package.json`: its `exports` map (when it names one) and its `main`-style fields; `None` when the
/// manifest is missing or declares neither. Every target is made project-relative and must stay inside the package.
pub(super) fn read_package_entries(
    ctx: &dyn ResolutionContext,
    dir: &str,
) -> Option<PackageEntries> {
    let pkg = read_jsonc_file(ctx, &join_path(dir, "package.json"))?;
    let exports = match pkg.get("exports") {
        None | Some(OrderedJson::Null) => None,
        Some(value) => Some(exports_map(value, dir)),
    };
    let main: Vec<String> = MAIN_FIELDS
        .iter()
        .filter_map(|field| pkg.get(field).and_then(OrderedJson::as_str))
        .filter_map(|t| package_target(dir, t))
        .collect();
    let main = (!main.is_empty()).then(|| unique(main.into_iter()));
    (exports.is_some() || main.is_some()).then_some(PackageEntries { exports, main })
}

/// The non-empty `name` field of `<dir>/package.json`; `None` when the manifest is missing, unreadable or nameless.
pub(super) fn read_package_name(ctx: &dyn ResolutionContext, dir: &str) -> Option<String> {
    let pkg = read_jsonc_file(ctx, &join_path(dir, "package.json"))?;
    pkg.get("name")
        .and_then(OrderedJson::as_str)
        .filter(|n| !n.is_empty())
        .map(String::from)
}

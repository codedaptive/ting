//! `read_ohpm_file_deps`: the `file:` dependencies of an oh-package.json5.

use resolve_base_model::context::ResolutionContext;
use resolve_base_jsonc::read_jsonc_file;
use resolve_base_jsonc::OrderedJson;
use resolve_base_paths::escapes_root;
use resolve_base_paths::join_path;

/// The `file:` dependencies of one oh-package.json5 as (name, target as written). Registry dependencies
/// (`"@ohos/axios": "^2.0.0"`) are ignored and stay external.
pub(super) fn read_ohpm_file_deps(
    ctx: &dyn ResolutionContext,
    manifest: &str,
) -> Vec<(String, String)> {
    let Some(parsed) = read_jsonc_file(ctx, manifest) else {
        return Vec::new();
    };
    let deps = parsed
        .get("dependencies")
        .and_then(OrderedJson::entries)
        .unwrap_or_default();
    deps.iter()
        .filter_map(|(name, value)| {
            let target = value.as_str()?.strip_prefix("file:")?.trim();
            (!target.is_empty()).then(|| (name.clone(), target.to_string()))
        })
        .collect()
}

/// `<dir>/oh-package.json5`'s `main` as a project-relative path; `None` when the manifest or the field is missing,
/// blank, or the path leaves the project.
pub(super) fn read_ohpm_main(ctx: &dyn ResolutionContext, dir: &str) -> Option<String> {
    let manifest = read_jsonc_file(ctx, &join_path(dir, "oh-package.json5"))?;
    let main = manifest.get("main").and_then(OrderedJson::as_str)?.trim();
    if main.is_empty() || main.starts_with('/') {
        return None;
    }
    let entry = join_path(dir, main);
    (!escapes_root(&entry)).then_some(entry)
}

const FIELDS: [&str; 4] = [
    "dependencies",
    "devDependencies",
    "optionalDependencies",
    "peerDependencies",
];

/// The `file:`, `link:` and `portal:` target of a dependency value; `None` for a registry version or a blank path.
fn path_target(value: &str) -> Option<&str> {
    let rest = ["file:", "link:", "portal:"]
        .iter()
        .find_map(|scheme| value.trim().strip_prefix(scheme))?;
    let rest = rest.trim();
    (!rest.is_empty()).then_some(rest)
}

/// A package.json's path dependencies from every dependency field, as (name, target as written).
pub(super) fn read_npm_path_deps(
    ctx: &dyn ResolutionContext,
    manifest: &str,
) -> Vec<(String, String)> {
    let Some(pkg) = read_jsonc_file(ctx, manifest) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for field in FIELDS {
        for (name, value) in pkg
            .get(field)
            .and_then(OrderedJson::entries)
            .unwrap_or_default()
        {
            if let Some(target) = value.as_str().and_then(path_target) {
                out.push((name.clone(), target.to_string()));
            }
        }
    }
    out
}

//! `ProjectConfig::manifest_scope`: a directory's manifests, read once and layered on its parent's.

use std::rc::Rc;

use super::manifest_scope::ManifestScope;
use super::project_config::ProjectConfig;
use resolve_base_model::context::ResolutionContext;
use resolve_base_jsonc::read_jsonc_file;
use resolve_base_paths::dir_of;

/// A dependency version that names a package of this repository: `workspace:*`, `file:../shared`, `link:..`.
fn is_local_version(version: &str) -> bool {
    ["workspace:", "file:", "link:", "portal:"]
        .iter()
        .any(|p| version.starts_with(p))
}

/// A Deno import-map target outside the repository: a registry or a URL.
fn is_remote_target(target: &str) -> bool {
    ["jsr:", "npm:", "http:", "https:"]
        .iter()
        .any(|p| target.starts_with(p))
}

fn manifest_path(dir: &str, file: &str) -> String {
    if dir.is_empty() {
        file.to_string()
    } else {
        format!("{dir}/{file}")
    }
}

fn add_package_json(ctx: &dyn ResolutionContext, dir: &str, scope: &mut ManifestScope) {
    let Some(text) = ctx.read_file(&manifest_path(dir, "package.json")) else {
        return;
    };
    let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) else {
        return;
    };
    if let Some(name) = json
        .get("name")
        .and_then(|n| n.as_str())
        .filter(|n| !n.is_empty())
    {
        scope.own.insert(name.to_string());
    }
    for field in [
        "dependencies",
        "devDependencies",
        "peerDependencies",
        "optionalDependencies",
    ] {
        let Some(deps) = json.get(field).and_then(|d| d.as_object()) else {
            continue;
        };
        for (dep, version) in deps {
            match version.as_str() {
                Some(v) if is_local_version(v) => scope.own.insert(dep.clone()),
                _ => scope.deps.insert(dep.clone()),
            };
        }
    }
}

fn add_deno_imports(ctx: &dyn ResolutionContext, dir: &str, scope: &mut ManifestScope) {
    for file in ["deno.json", "deno.jsonc"] {
        let Some(json) = read_jsonc_file(ctx, &manifest_path(dir, file)) else {
            continue;
        };
        let Some(imports) = json.get("imports").and_then(|i| i.entries()) else {
            continue;
        };
        for (key, target) in imports {
            if target.as_str().is_some_and(is_remote_target) {
                scope.deps.insert(key.trim_end_matches('/').to_string());
            }
        }
    }
}

impl ProjectConfig {
    /// The packages the manifests of `dir` and of every directory above it declare.
    pub(super) fn manifest_scope(
        &self,
        ctx: &dyn ResolutionContext,
        dir: &str,
    ) -> Rc<ManifestScope> {
        if let Some(hit) = self.scopes.borrow().get(dir) {
            return hit.clone();
        }
        let mut scope = if dir.is_empty() {
            ManifestScope::default()
        } else {
            (*self.manifest_scope(ctx, dir_of(dir))).clone()
        };
        add_package_json(ctx, dir, &mut scope);
        add_deno_imports(ctx, dir, &mut scope);
        let scope = Rc::new(scope);
        self.scopes
            .borrow_mut()
            .insert(dir.to_string(), scope.clone());
        scope
    }
}

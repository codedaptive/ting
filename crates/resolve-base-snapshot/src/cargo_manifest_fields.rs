//! `cargo_manifest_fields`: what resolution reads from one Cargo manifest, as the text its digest covers.

use resolve_base_cargo::{
    parse_lib_name, parse_package_name, parse_target_paths, parse_workspace_members, rust_manifest_dependencies, DependencyKind,
    ManifestDependency, RustTargetPaths,
};

/// `s` as a JSON string literal.
fn json_string(s: &str) -> String {
    serde_json::Value::from(s).to_string()
}

/// `items` as a JSON array of strings.
fn json_strings(items: &[String]) -> String {
    format!("[{}]", items.iter().map(|item| json_string(item)).collect::<Vec<_>>().join(","))
}

/// The fork's `RustTargetPaths` object as `JSON.stringify` writes it: `bins`, `others`, then `lib` only when set,
/// since the fork assigns `lib` after building the object and a missing key is not written.
fn target_paths_json(paths: &RustTargetPaths) -> String {
    let lib = paths.lib.as_deref().map(|lib| format!(",\"lib\":{}", json_string(lib))).unwrap_or_default();
    format!("{{\"bins\":{},\"others\":{}{lib}}}", json_strings(&paths.bins), json_strings(&paths.others))
}

/// One fork `RustManifestDependency` as `JSON.stringify` writes it: `key`, `pkg`, `workspace`, `kind`, then `path`
/// only when set.
fn dependency_json(dep: &ManifestDependency) -> String {
    let kind = match dep.kind {
        DependencyKind::Normal => "normal",
        DependencyKind::Dev => "dev",
        DependencyKind::Build => "build",
        DependencyKind::Workspace => "workspace",
    };
    let path = dep.path.as_deref().map(|path| format!(",\"path\":{}", json_string(path))).unwrap_or_default();
    format!(
        "{{\"key\":{},\"pkg\":{},\"workspace\":{},\"kind\":\"{kind}\"{path}}}",
        json_string(&dep.key),
        json_string(&dep.pkg),
        dep.workspace
    )
}

/// The bytes of the fork's `cargoManifestFields` (fork 4fdda779 src/resolution/name-matcher.ts:9601):
/// `JSON.stringify([members, packageName, targetPaths, dependencies])` of the manifest `text`, compact and in the
/// fork's key order, the package name `null` when there is none; then, only when the manifest sets a `[lib]` name,
/// `\n` and that name as a JSON string. The lib name follows the fork fields so the fork bytes stay a prefix, and a
/// `[lib]` name edit moves the digest. A version, edition or profile edit moves none of it.
pub(super) fn cargo_manifest_fields(text: &str) -> String {
    let name = parse_package_name(text).map_or_else(|| "null".to_string(), |name| json_string(&name));
    let deps: Vec<String> = rust_manifest_dependencies(text).iter().map(dependency_json).collect();
    let lib = parse_lib_name(text).map(|lib| format!("\n{}", json_string(&lib))).unwrap_or_default();
    format!(
        "[{},{name},{},[{}]]{lib}",
        json_strings(&parse_workspace_members(text)),
        target_paths_json(&parse_target_paths(text)),
        deps.join(",")
    )
}

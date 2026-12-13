//! The dependencies a project's `package.json` manifests declare (fork frameworks/package-deps.ts:1-91).

use crate::deep_script_directories::deep_script_directories;
use crate::max_manifests::MAX_MANIFESTS;
use ::resolve_base_model::context::ResolutionContext;
use std::collections::BTreeSet;

/// The dependency groups whose names count (package-deps.ts:82).
const GROUPS: [&str; 3] = ["dependencies", "devDependencies", "peerDependencies"];

/// Every name under `dependencies`, `devDependencies` and `peerDependencies` of the root `package.json`, of the
/// manifests one and two directories down from an indexed file, and of those in deeper directories above script files
/// (`deep_script_directories`), reading at most [`MAX_MANIFESTS`] past the root. A manifest that is missing, empty or
/// not JSON contributes nothing. The fork's per-context cache (:23-45) is not ported: detection reads once per
/// registry detect.
pub(crate) fn declared_dependencies(ctx: &dyn ResolutionContext) -> BTreeSet<String> {
    let files = ctx.get_all_files();
    let mut manifests = vec!["package.json".to_string()];
    for dir in shallow_directories(&files) {
        if manifests.len() > MAX_MANIFESTS {
            break;
        }
        let manifest = format!("{dir}package.json");
        if !dir.contains("node_modules") && ctx.file_exists(&manifest) {
            manifests.push(manifest);
        }
    }
    if manifests.len() <= MAX_MANIFESTS {
        for dir in deep_script_directories(&files) {
            if manifests.len() > MAX_MANIFESTS {
                break;
            }
            let manifest = format!("{dir}package.json");
            if ctx.file_exists(&manifest) {
                manifests.push(manifest);
            }
        }
    }
    let mut names = BTreeSet::new();
    for content in manifests.iter().filter_map(|manifest| ctx.read_file(manifest)) {
        let Ok(pkg) = serde_json::from_str::<serde_json::Value>(&content) else {
            continue;
        };
        for group in GROUPS.iter().filter_map(|group| pkg.get(group)?.as_object()) {
            names.extend(group.keys().cloned());
        }
    }
    names
}

/// The first one and first two directories of each indexed file, in first-seen order, stopping once more than
/// `MAX_MANIFESTS * 8` are collected (package-deps.ts:53-61).
fn shallow_directories(files: &[String]) -> Vec<String> {
    let mut dirs: Vec<String> = Vec::new();
    for file in files {
        let segs: Vec<&str> = file.split('/').collect();
        let candidates = [
            (segs.len() > 1).then(|| format!("{}/", segs[0])),
            (segs.len() > 2).then(|| format!("{}/{}/", segs[0], segs[1])),
        ];
        for dir in candidates.into_iter().flatten() {
            if !dirs.contains(&dir) {
                dirs.push(dir);
            }
        }
        if dirs.len() > MAX_MANIFESTS * 8 {
            break;
        }
    }
    dirs
}

//! `resolve_cfml_component_path`: the CFML component a dotted or relative component path names.

use crate::cfml_components_named::cfml_components_named;
use resolve_visibility::is_test_suite_path;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_files::is_test_path;
use shared_model::Node;

/// The CFML component `r`'s name is the path of (fork `resolveCfmlComponentPath`, index.ts:3987-4066), or `None`.
///
/// A name with a `/` is a path relative to the referencing file's directory (`../base`, `sub/thing.cfc`): the
/// component whose file is exactly that path plus `.cfc`, compared case-insensitively, at 0.95 by file path; a path
/// that climbs above the project root names nothing. A dotted name (`coldbox.system.web.Controller`) names the
/// components so called by their folders: each candidate scores the folder segments that match the path's, compared
/// right to left without case, and the one best-scoring candidate wins, at 0.9 by qualified name. A path of one folder
/// segment also reaches a component at the project root whose file is named like it (`wheels.JobWorker`, `wheels`
/// being the mapping onto the root), scored as half a folder and so below any folder-corroborated candidate, at 0.8.
/// Candidates are looked up by the name as written (`get_nodes_by_name`), as the fork does here. A component in
/// a test suite is no candidate from a file that is not a test, and a tie between a component and test suites
/// mirroring its path goes to the component. No corroborating folder, or a tie, names nothing.
pub(crate) fn resolve_cfml_component_path(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    if r.reference_name.contains('/') {
        return relative_component(r, ctx);
    }
    let segments: Vec<&str> = r.reference_name.split('.').map(str::trim).filter(|s| !s.is_empty()).collect();
    let (class_name, dir_segments) = segments.split_last().filter(|(_, dirs)| !dirs.is_empty())?;
    let from_test = is_test_path(&r.file_path);
    let mut best = 0;
    let mut tied: Vec<Node> = Vec::new();
    for candidate in cfml_components_named(class_name, ctx) {
        if !from_test && is_test_suite_path(&candidate.file_path) {
            continue;
        }
        let score = folder_score(&candidate.file_path, class_name, dir_segments);
        if score > best {
            best = score;
            tied = vec![candidate];
        } else if score == best && score > 0 {
            tied.push(candidate);
        }
    }
    if tied.len() > 1 {
        tied.retain(|c| !is_test_suite_path(&c.file_path));
    }
    match tied.as_slice() {
        [only] if best > 0 => {
            let confidence = if best >= 2 { 0.9 } else { 0.8 };
            Some(ResolvedRef::new(r, &only.id, confidence, ResolvedBy::QualifiedName))
        }
        _ => None,
    }
}

/// The relative form: the path resolved from the referencing file's directory, matched exactly without case.
fn relative_component(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    let name = &r.reference_name;
    let rel = match name.len().checked_sub(4) {
        Some(cut) if name.is_char_boundary(cut) && name[cut..].eq_ignore_ascii_case(".cfc") => &name[..cut],
        _ => name.as_str(),
    };
    let from = r.file_path.replace('\\', "/");
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for segment in rel.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(segment),
        }
    }
    let class_name = parts.last().filter(|last| !last.is_empty())?;
    let want = format!("{}.cfc", parts.join("/")).to_lowercase();
    let target = cfml_components_named(class_name, ctx)
        .into_iter()
        .find(|c| c.file_path.replace('\\', "/").to_lowercase() == want)?;
    Some(ResolvedRef::new(r, &target.id, 0.95, ResolvedBy::FilePath))
}

/// The candidate's score in half segments: two for each of the path's folder segments that matches the candidate
/// file's folders, right to left, compared lowercased; one for a root component a one-folder path names by the mapping
/// onto the root, which ranks it below any folder-corroborated candidate.
fn folder_score(file_path: &str, class_name: &str, dir_segments: &[&str]) -> usize {
    let normal = file_path.replace('\\', "/");
    let mut dirs: Vec<&str> = normal.split('/').collect();
    dirs.pop();
    let matched = dir_segments
        .iter()
        .rev()
        .zip(dirs.iter().rev())
        .take_while(|(want, have)| want.to_lowercase() == have.to_lowercase())
        .count();
    let lower = file_path.to_lowercase();
    let stem = lower.strip_suffix(".cfc").unwrap_or(&lower);
    if matched == 0 && dirs.is_empty() && dir_segments.len() == 1 && stem == class_name.to_lowercase() {
        return 1;
    }
    2 * matched
}

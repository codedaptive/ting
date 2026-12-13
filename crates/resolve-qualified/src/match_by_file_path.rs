//! `match_by_file_path`: resolve a path-like reference to the file node it names.

use resolve_rank::compute_path_proximity;
use resolve_base_model::context::ResolutionContext;
use resolve_base_paths::dir_of;
use resolve_base_model::types::same_language_family;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_model::{Node, NodeKind};

/// Resolves a path-like reference (fork `matchByFilePath`, `name-matcher.ts:63-126`) to a file node.
///
/// The reference must contain `/` or end in a short extension (`Foo.h`, an Objective-C `#import`); a bare name
/// without one is a symbol, left to the other strategies. The file nodes named by the basename are then ranked in
/// three tiers: a node whose qualified name or path equals the reference (0.95, the first such node); nodes whose
/// qualified name or path ends with it (0.85, the closest to the referencing file); else the only file node of that
/// basename (0.7). Several basename matches with neither give `None`. A Dart `imports` reference never gets here:
/// `match_reference` decides it by URI (`decide_dart_reference`).
pub fn match_by_file_path(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    let reference = r.reference_name.as_str();
    if !reference.contains('/') && !ends_in_short_extension(reference) {
        return None;
    }
    let basename = reference.rsplit('/').next().unwrap_or_default();
    if basename.is_empty() {
        return None;
    }
    let files: Vec<Node> = ctx
        .get_nodes_by_name(basename)
        .into_iter()
        .filter(|n| n.kind == NodeKind::File)
        .collect();
    let resolved = |n: &Node, confidence: f64| Some(ResolvedRef::new(r, &n.id, confidence, ResolvedBy::FilePath));
    if let Some(exact) = files.iter().find(|n| n.qualified_name == reference || n.file_path == reference) {
        return resolved(exact, 0.95);
    }
    let suffixes: Vec<&Node> = files
        .iter()
        .filter(|n| n.qualified_name.ends_with(reference) || n.file_path.ends_with(reference))
        .collect();
    if let Some(closest) = pick_closest_file_node(&suffixes, r) {
        return resolved(closest, 0.85);
    }
    match files.as_slice() {
        [only] => resolved(only, 0.7),
        _ => None,
    }
}

/// True when `name` ends in `.` plus a letter and up to three letters or digits (the fork's
/// `/\.[A-Za-z][A-Za-z0-9]{0,3}$/`): `Foo.h` and `app.ts` pass, `data.jsonl` and `Foo` do not.
fn ends_in_short_extension(name: &str) -> bool {
    let Some((_, ext)) = name.rsplit_once('.') else {
        return false;
    };
    let mut chars = ext.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && ext.len() <= 4
        && chars.all(|c| c.is_ascii_alphanumeric())
}

/// The suffix match closest to the referencing file (fork `pickClosestFileNode`, `name-matcher.ts:135-155`); `None`
/// when there are no candidates.
///
/// Candidates in the referencing file's own directory are preferred, since a C/C++ `#include "X.h"` resolves
/// relative to the including file; with none there, all candidates compete. Each scores its directory proximity plus
/// 5 when its language shares the reference's family: 5 is a third of one shared directory (15 points), so below the
/// cap the family breaks ties between equally close candidates and never outweighs a shared directory (five shared
/// plus 5 equals 80, level with six shared). The proximity caps at 80 from six shared directories, so there the family
/// can outrank a candidate one directory closer: six shared plus 5 is 85, seven shared without the family is 80. The
/// first strictly highest score wins.
fn pick_closest_file_node<'a>(candidates: &[&'a Node], r: &UnresolvedRef) -> Option<&'a Node> {
    let ref_dir = dir_of(&r.file_path);
    let same_dir: Vec<&'a Node> = candidates.iter().copied().filter(|c| dir_of(&c.file_path) == ref_dir).collect();
    let pool = if same_dir.is_empty() { candidates } else { same_dir.as_slice() };
    let mut best: Option<(&'a Node, usize)> = None;
    for &c in pool {
        let family_bonus = if same_language_family(c.language, r.language) { 5 } else { 0 };
        let score = compute_path_proximity(&r.file_path, &c.file_path) + family_bonus;
        if best.is_none_or(|(_, top)| score > top) {
            best = Some((c, score));
        }
    }
    best.map(|(node, _)| node)
}

//! `find_best_match`: the best of several same-named candidates.

use crate::closest_copy::closest_copy;
use crate::dir_segments::dir_segments;
use crate::path_proximity_from_dirs::path_proximity_from_dirs;
use resolve_base_model::types::same_ranking_language;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Node;
use shared_model::NodeKind;
use shared_model::ReferenceKind;

fn kind_bonus(r: &UnresolvedRef, n: &Node) -> f64 {
    let callable = matches!(n.kind, NodeKind::Function | NodeKind::Method);
    let class_like = matches!(
        n.kind,
        NodeKind::Class | NodeKind::Struct | NodeKind::Union | NodeKind::Interface
    );
    match r.reference_kind {
        ReferenceKind::Edge(EdgeKind::Calls) if callable => 25.0,
        ReferenceKind::Edge(EdgeKind::Instantiates) if class_like => 25.0,
        ReferenceKind::Edge(EdgeKind::Decorates) if callable => 25.0,
        ReferenceKind::Edge(EdgeKind::Decorates)
            if matches!(n.kind, NodeKind::Class | NodeKind::Interface) =>
        {
            15.0
        }
        _ => 0.0,
    }
}

/// +51 for the reference's own language, +50 for a language ranked with it (C, C++ and Objective-C), -80 otherwise
/// (fork `findBestMatch`, `name-matcher.ts:31969-31976`): the extra point lets the reference's own language win a tie.
fn language_score(r: &UnresolvedRef, c: &Node) -> f64 {
    if c.language == r.language {
        51.0
    } else if same_ranking_language(c.language, r.language) {
        50.0
    } else {
        -80.0
    }
}

fn score(r: &UnresolvedRef, dirs: &[&str], c: &Node) -> f64 {
    let mut score = 0.0;
    if c.file_path == r.file_path {
        score += 100.0;
    }
    score += path_proximity_from_dirs(dirs, &c.file_path) as f64;
    score += language_score(r, c);
    score += kind_bonus(r, c);
    if c.is_exported == Some(true) {
        score += 10.0;
    }
    if c.file_path == r.file_path && c.start_line != 0 {
        let distance = (f64::from(c.start_line) - f64::from(r.line)).abs();
        score += (20.0 - distance / 10.0).max(0.0);
    }
    score
}

/// Picks the best of several candidates: same file (+100), directory proximity (up to +80), language (+51 for the
/// reference's own, +50 for one ranked with it by `same_ranking_language`, else -80), a kind that suits the reference
/// (+25, +15 for a decorated class), exported (+10), and the line distance in the same file (up to +20). When any
/// same-ranking candidate exists, the others are skipped before scoring. A tie between copies of one symbol goes to the
/// caller's own copy.
pub fn find_best_match<'a>(r: &UnresolvedRef, candidates: &[&'a Node]) -> Option<&'a Node> {
    let dirs = dir_segments(&r.file_path);
    let has_same_language = candidates
        .iter()
        .any(|c| same_ranking_language(c.language, r.language));
    let mut best_score = -1.0;
    let mut best: Option<&'a Node> = None;
    let mut tied: Vec<&'a Node> = Vec::new();
    for &c in candidates {
        if has_same_language && !same_ranking_language(c.language, r.language) {
            continue;
        }
        let s = score(r, &dirs, c);
        if s > best_score {
            best_score = s;
            best = Some(c);
            tied = vec![c];
        } else if s == best_score {
            tied.push(c);
        }
    }
    if tied.len() > 1 {
        if let Some(copy) = closest_copy(r, &tied) {
            return Some(copy);
        }
    }
    best
}

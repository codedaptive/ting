//! `pick_declaration`: of scored declarations, the one a site means.

use crate::scored::Scored;
use resolve_rank::shared_dir_depth;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// Of scored declarations, the one a site means: the innermost scope (Swift looks a bare name up innermost first),
/// then the same file, then the nearest directory; a tie is none. One declaration per file counts: a framework
/// resolver's one-line twin of a declaration (`@main struct App`) is the same type, so the longer one stands.
pub fn pick_declaration(scored: &[Scored], r: &UnresolvedRef) -> Option<Node> {
    let deepest = scored.iter().map(|s| s.depth).max()?;
    let mut by_file: Vec<Node> = Vec::new();
    for s in scored.iter().filter(|s| s.depth == deepest) {
        match by_file.iter_mut().find(|n| n.file_path == s.node.file_path) {
            Some(had) => {
                if s.node.end_line - s.node.start_line > had.end_line - had.start_line {
                    *had = s.node.clone();
                }
            }
            None => by_file.push(s.node.clone()),
        }
    }
    if by_file.len() <= 1 {
        return by_file.pop();
    }
    if let Some(same) = by_file.iter().find(|n| n.file_path == r.file_path) {
        return Some(same.clone());
    }
    let near = by_file
        .iter()
        .map(|n| shared_dir_depth(&n.file_path, &r.file_path))
        .max()?;
    let mut nearest: Vec<&Node> = by_file
        .iter()
        .filter(|n| shared_dir_depth(&n.file_path, &r.file_path) == near)
        .collect();
    if nearest.len() == 1 {
        nearest.pop().cloned()
    } else {
        None
    }
}

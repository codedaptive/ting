//! `narrow_matches`: several definitions narrowed by a `file` or `line` hint.

use ::shared_model::Node;

/// The fork's narrowing in `handleNode`: `file` keeps the definitions whose path contains it (backslashes as `/`,
/// case ignored); then `line`, among several, keeps those whose lines hold it, else the one starting nearest it.
/// A hint that matches nothing is ignored, so the result is never empty.
pub fn narrow_matches(matches: Vec<Node>, file: Option<&str>, line: Option<f64>) -> Vec<Node> {
    let norm = |p: &str| p.replace('\\', "/").to_lowercase();
    let mut narrowed = matches;
    if let Some(file) = file {
        let wanted = norm(file);
        let by_file: Vec<Node> = narrowed
            .iter()
            .filter(|n| norm(&n.file_path).contains(&wanted))
            .cloned()
            .collect();
        if !by_file.is_empty() {
            narrowed = by_file;
        }
    }
    if let Some(line) = line.filter(|_| narrowed.len() > 1) {
        let holding: Vec<Node> = narrowed
            .iter()
            .filter(|n| f64::from(n.start_line) <= line && f64::from(n.end_line) >= line)
            .cloned()
            .collect();
        narrowed = if holding.is_empty() {
            let distance = |n: &Node| (f64::from(n.start_line) - line).abs();
            let mut by_distance = narrowed;
            by_distance.sort_by(|a, b| distance(a).total_cmp(&distance(b)));
            by_distance.truncate(1);
            by_distance
        } else {
            holding
        };
    }
    narrowed
}

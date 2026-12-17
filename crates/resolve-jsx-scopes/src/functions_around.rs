//! `functions_around`: the functions whose lines hold another's (4fdda779 callback-synthesizer.ts:2335-2343).

use ::shared_model::Node;

/// The functions among `parents` whose lines hold `func`'s on a span of their own, innermost first: the later
/// start first, then the earlier end.
pub fn functions_around<'n>(parents: &[&'n Node], func: &Node) -> Vec<&'n Node> {
    let mut around: Vec<&Node> = parents
        .iter()
        .copied()
        .filter(|n| {
            n.start_line <= func.start_line
                && n.end_line >= func.end_line
                && (n.start_line != func.start_line || n.end_line != func.end_line)
        })
        .collect();
    around.sort_by(|a, b| b.start_line.cmp(&a.start_line).then(a.end_line.cmp(&b.end_line)));
    around
}

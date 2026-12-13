use super::evaluate_glob_assertion;
use super::GlobNode;
use super::GlobState;

/// JS lookbehind evaluates its concatenation right-to-left, including capture greediness and references.
pub(super) fn backward_glob_leaf(
    node: &GlobNode,
    path: &[u16],
    state: GlobState,
) -> Vec<GlobState> {
    let position = state.position;
    let start = match node {
        GlobNode::Literal(text) => position
            .checked_sub(text.len())
            .filter(|start| path.get(*start..position) == Some(text.as_slice())),
        GlobNode::Class { ranges, negated } => position.checked_sub(1).filter(|start| {
            path.get(*start).is_some_and(|unit| {
                ranges.iter().any(|(a, b)| *a <= *unit && *unit <= *b) != *negated
            })
        }),
        GlobNode::Any { slash, dot } => position.checked_sub(1).filter(|start| {
            path.get(*start)
                .is_some_and(|unit| (*slash || *unit != 47) && (*dot || *unit != 46))
        }),
        GlobNode::Star { globstar } => {
            let mut start = position;
            while let Some(previous) = start.checked_sub(1) {
                let unit = path[previous];
                if (!globstar && unit == 47)
                    || (*globstar
                        && (!evaluate_glob_assertion(&GlobNode::NonEmpty, path, previous)
                            || (unit == 46 && (previous == 0 || path[previous - 1] == 47))))
                {
                    break;
                }
                start = previous;
            }
            return (start..=position)
                .rev()
                .map(|position| GlobState {
                    position,
                    ..state.clone()
                })
                .collect();
        }
        _ => evaluate_glob_assertion(node, path, position).then_some(position),
    };
    start
        .into_iter()
        .map(|position| GlobState {
            position,
            ..state.clone()
        })
        .collect()
}

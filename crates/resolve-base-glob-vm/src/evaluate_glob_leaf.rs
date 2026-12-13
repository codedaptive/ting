use super::evaluate_glob_assertion;
use super::GlobNode;
use super::GlobState;

pub(super) fn evaluate_glob_leaf(
    node: &GlobNode,
    path: &[u16],
    state: GlobState,
) -> Vec<GlobState> {
    let position = state.position;
    let consumed = match node {
        GlobNode::Literal(text) => path
            .get(position..position.saturating_add(text.len()))
            .filter(|tail| *tail == text.as_slice())
            .map(|_| text.len()),
        GlobNode::Class { ranges, negated } => path
            .get(position)
            .filter(|unit| ranges.iter().any(|(a, b)| *a <= **unit && **unit <= *b) != *negated)
            .map(|_| 1),
        GlobNode::Any { slash, dot } => path
            .get(position)
            .filter(|unit| (*slash || **unit != 47) && (*dot || **unit != 46))
            .map(|_| 1),
        GlobNode::Star { globstar } => {
            let mut end = position;
            while let Some(unit) = path.get(end) {
                if !globstar && *unit == 47 {
                    break;
                }
                if *globstar
                    && (!evaluate_glob_assertion(&GlobNode::NonEmpty, path, end)
                        || (*unit == 46 && (end == 0 || path[end - 1] == 47)))
                {
                    break;
                }
                end += 1;
            }
            return (position..=end)
                .map(|position| GlobState {
                    position,
                    ..state.clone()
                })
                .collect();
        }
        _ => evaluate_glob_assertion(node, path, position).then_some(0),
    };
    consumed
        .into_iter()
        .map(|length| GlobState {
            position: position + length,
            ..state.clone()
        })
        .collect()
}

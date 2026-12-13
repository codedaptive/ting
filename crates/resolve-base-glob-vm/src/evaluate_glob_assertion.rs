use super::GlobNode;

pub(super) fn evaluate_glob_assertion(node: &GlobNode, path: &[u16], position: usize) -> bool {
    match node {
        GlobNode::Boundary(positive) => {
            let before = position
                .checked_sub(1)
                .and_then(|p| path.get(p))
                .is_some_and(|u| word(*u));
            (before != path.get(position).is_some_and(|u| word(*u))) == *positive
        }
        GlobNode::End => position == path.len(),
        // ONE_CHAR is JS (?=.), whose dot excludes all four line terminators without the s flag.
        GlobNode::NonEmpty => path
            .get(position)
            .is_some_and(|u| !matches!(u, 10 | 13 | 0x2028 | 0x2029)),
        GlobNode::NoDot => path.get(position) != Some(&46),
        GlobNode::NoDotSegment => !matches!(
            path.get(position..),
            Some([] | [47, ..] | [46] | [46, 47, ..])
        ),
        _ => false,
    }
}

fn word(unit: u16) -> bool {
    matches!(unit, 48..=57 | 65..=90 | 95 | 97..=122)
}

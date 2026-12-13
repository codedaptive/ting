use super::parse_glob_atom;
use super::CargoGlobError;
use super::GlobNode;
use super::GlobParse;
use std::ops::Range;

/// Parse one expression without descending into its deferred groups or braces.
pub(super) fn parse_glob_segment(
    parser: &mut GlobParse<'_>,
    range: Range<usize>,
    depth: usize,
    grouped: bool,
    fastpath: bool,
) -> Result<GlobNode, CargoGlobError> {
    let input = &parser.input[range.clone()];
    let mut branches = Vec::new();
    let mut nodes = Vec::new();
    let mut index = 0;
    while index < input.len() {
        if input[index] == 124 {
            branches.push(GlobNode::Sequence(std::mem::take(&mut nodes)));
            index += 1;
            continue;
        }
        if input[index] == 63
            && index > 0
            && input[index - 1] == 41
            && input.get(index + 1) != Some(&40)
        {
            if let Some(body) = nodes.pop() {
                nodes.push(GlobNode::Repeat {
                    body: Box::new(body),
                    minimum: 0,
                    once: true,
                });
                index += 1;
                continue;
            }
        }
        if input[index] == 43
            && index > 0
            && input.get(index + 1) != Some(&40)
            && (grouped || matches!(input[index - 1], 41 | 93 | 125))
        {
            if let Some(body) = nodes.pop() {
                if matches!(body, GlobNode::Repeat { .. }) {
                    return Ok(GlobNode::Never);
                }
                let body = match body {
                    GlobNode::Literal(mut text) if text.len() > 1 => {
                        let last = text.pop().into_iter().collect();
                        nodes.push(GlobNode::Literal(text));
                        GlobNode::Literal(last)
                    }
                    body => body,
                };
                nodes.push(GlobNode::Repeat {
                    body: Box::new(body),
                    minimum: 1,
                    once: false,
                });
                index += 1;
                continue;
            }
        }
        let node = parse_glob_atom(parser, range.clone(), &mut index, depth, grouped, fastpath)?;
        match (nodes.last_mut(), node) {
            (Some(GlobNode::Literal(previous)), GlobNode::Literal(text)) => previous.extend(text),
            (_, node) => nodes.push(node),
        }
    }
    branches.push(GlobNode::Sequence(nodes));
    if branches.len() == 1 {
        Ok(branches.remove(0))
    } else {
        Ok(GlobNode::Alternate(branches))
    }
}

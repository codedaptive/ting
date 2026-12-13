use super::parse_glob_brace;
use super::parse_glob_class;
use super::parse_glob_escape;
use super::parse_glob_group;
use super::parse_glob_star;
use super::CargoGlobError;
use super::GlobNode;
use super::GlobParse;
use std::ops::Range;

pub(super) fn parse_glob_atom(
    parser: &mut GlobParse<'_>,
    range: Range<usize>,
    index: &mut usize,
    depth: usize,
    grouped: bool,
    fastpath: bool,
) -> Result<GlobNode, CargoGlobError> {
    let input = &parser.input[range.clone()];
    let start = *index;
    let unit = input[start];
    *index += 1;
    if matches!(unit, 33 | 42 | 43 | 63 | 64)
        && input.get(*index) == Some(&40)
        && input.get(*index + 1) != Some(&63)
    {
        return parse_glob_group(parser, range, index, depth, Some(unit));
    }
    match unit {
        0 => Ok(GlobNode::Literal(Vec::new())),
        92 => parse_glob_escape(input, index),
        34 => {
            let mut nodes = Vec::new();
            while let Some(unit) = input.get(*index).copied() {
                *index += 1;
                match unit {
                    34 => break,
                    92 => nodes.push(parse_glob_escape(input, index)?),
                    unit => nodes.push(GlobNode::Literal(vec![unit])),
                }
            }
            Ok(GlobNode::Sequence(nodes))
        }
        40 => {
            *index = start;
            parse_glob_group(parser, range, index, depth, None)
        }
        91 => parse_glob_class(input, index, true),
        123 => parse_glob_brace(parser, range, index, depth),
        63 if grouped && start == 0 => Ok(GlobNode::Literal(vec![63])),
        63 => Ok(GlobNode::Any {
            slash: false,
            dot: (start == 0 && depth > 0) || (start > 0 && input[start - 1] != 47),
        }),
        42 => {
            *index = start;
            Ok(parse_glob_star(input, index, depth == 0, fastpath))
        }
        47 if input[*index..]
            .split(|u| *u == 47)
            .all(|part| part == [42, 42]) =>
        {
            *index = input.len();
            Ok(GlobNode::Repeat {
                body: Box::new(GlobNode::Sequence(vec![
                    GlobNode::Literal(vec![47]),
                    GlobNode::Star { globstar: true },
                ])),
                minimum: 0,
                once: true,
            })
        }
        _ => Ok(GlobNode::Literal(vec![unit])),
    }
}

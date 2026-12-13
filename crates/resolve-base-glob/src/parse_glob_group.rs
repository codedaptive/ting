use super::defer_glob;
use super::rewrite_repeated_extglob;
use super::CargoGlobError;
use super::GlobGroupPrefix;
use super::GlobNode;
use super::GlobParse;
use std::ops::Range;

pub(super) fn parse_glob_group(
    parser: &mut GlobParse<'_>,
    range: Range<usize>,
    index: &mut usize,
    depth: usize,
    operator: Option<u16>,
) -> Result<GlobNode, CargoGlobError> {
    let input = &parser.input[range.clone()];
    let open = *index;
    let Some(end) = parser.ends[range.start + open].filter(|end| *end < range.end) else {
        *index += 1;
        return Ok(match operator {
            Some(33) => GlobNode::Never,
            Some(42 | 43 | 63) => GlobNode::Sequence(vec![
                GlobNode::Repeat {
                    body: Box::new(GlobNode::Literal(vec![40])),
                    minimum: 0,
                    once: true,
                },
                GlobNode::Literal(vec![58]),
            ]),
            _ => GlobNode::Literal(vec![40]),
        });
    };
    let end = end - range.start;
    *index = end + 1;
    if matches!(operator, Some(42 | 43)) {
        if let Some(rewritten) = rewrite_repeated_extglob(&input[open - 1..=end]) {
            return Ok(
                if depth == 0 && open == 1 && matches!(rewritten, GlobNode::Repeat { .. }) {
                    GlobNode::Sequence(vec![GlobNode::NonEmpty, rewritten])
                } else {
                    rewritten
                },
            );
        }
    }
    let prefix = GlobGroupPrefix::new(input, open + 1, end, operator);
    let begin = prefix.begin;
    let mut body = defer_glob(
        parser,
        range.start + begin..range.start + end,
        depth + 1,
        true,
        false,
    );
    if let Some((positive, behind)) = prefix.look {
        return Ok(if behind {
            GlobNode::LookBehind {
                body: Box::new(body),
                positive,
            }
        } else {
            GlobNode::Look {
                body: Box::new(body),
                positive,
            }
        });
    }
    if prefix.capturing {
        body = match prefix.name {
            Some(name) => GlobNode::NamedCapture {
                body: Box::new(body),
                slot: range.start + open,
                name,
            },
            None => GlobNode::Capture {
                body: Box::new(body),
                slot: range.start + open,
            },
        };
    }
    let node = match operator {
        Some(42 | 43 | 63) => GlobNode::Repeat {
            body: Box::new(body),
            minimum: usize::from(operator == Some(43)),
            once: operator == Some(63),
        },
        Some(33) => {
            let globstar = input[begin..end].contains(&47);
            let rest = &input[*index..];
            let dot_suffix = input[begin..end].contains(&42)
                && rest.first() == Some(&46)
                && rest.len() > 1
                && !rest[1..].iter().any(|u| matches!(u, 47 | 92 | 46));
            if dot_suffix {
                body = GlobNode::Sequence(vec![
                    body,
                    defer_glob(
                        parser,
                        range.start + *index..range.end,
                        depth + 1,
                        false,
                        false,
                    ),
                ]);
            } else if globstar || rest.is_empty() {
                body = GlobNode::Sequence(vec![body, GlobNode::End]);
            }
            GlobNode::Sequence(vec![
                GlobNode::Look {
                    body: Box::new(body),
                    positive: false,
                },
                GlobNode::Star { globstar },
            ])
        }
        _ => body,
    };
    Ok(
        if depth == 0 && open == 1 && operator.is_some_and(|u| u != 64) {
            GlobNode::Sequence(vec![GlobNode::NonEmpty, node])
        } else {
            node
        },
    )
}

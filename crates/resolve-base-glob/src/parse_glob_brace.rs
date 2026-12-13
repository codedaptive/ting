use super::balanced_end;
use super::defer_glob;
use super::CargoGlobError;
use super::GlobNode;
use super::GlobParse;
use std::ops::Range;
use super::parse_glob_class;

pub(super) fn parse_glob_brace(
    parser: &mut GlobParse<'_>,
    range: Range<usize>,
    index: &mut usize,
    depth: usize,
) -> Result<GlobNode, CargoGlobError> {
    let start = range.start + *index - 1;
    let Some(end) = parser.ends[start].filter(|end| *end < range.end) else {
        *index = range.len();
        return Ok(GlobNode::Never);
    };
    let body = range.start + *index..end;
    *index = end + 1 - range.start;
    let (parts, ranged) = brace_parts(parser, body.clone());
    if parts.len() > 1 {
        let branches = parts
            .into_iter()
            .map(|p| defer_glob(parser, p, depth + 1, false, false))
            .collect();
        return Ok(GlobNode::Capture {
            body: Box::new(GlobNode::Alternate(branches)),
            slot: start,
        });
    }
    if ranged {
        return expand_glob_range(&parser.input[body]);
    }
    Ok(GlobNode::Sequence(vec![
        GlobNode::Literal(vec![123]),
        defer_glob(parser, body, depth + 1, false, false),
        GlobNode::Literal(vec![125]),
    ]))
}

fn brace_parts(parser: &GlobParse<'_>, range: Range<usize>) -> (Vec<Range<usize>>, bool) {
    let mut start = range.start;
    let mut cursor = start;
    let mut parts = Vec::new();
    let mut quoted = false;
    let mut ranged = false;
    while cursor < range.end {
        match parser.input[cursor] {
            92 => {
                cursor += 2;
                continue;
            }
            34 => quoted = !quoted,
            40 | 123 if !quoted => {
                if let Some(end) = parser.ends[cursor] {
                    cursor = end + 1;
                    continue;
                }
            }
            91 if !quoted => {
                if let Some(end) = balanced_end(parser.input, cursor, 91, 93) {
                    cursor = end + 1;
                    continue;
                }
            }
            46 if !quoted && parser.input.get(cursor + 1) == Some(&46) => ranged = true,
            44 if !quoted => {
                parts.push(start..cursor);
                start = cursor + 1;
            }
            _ => {}
        }
        cursor += 1;
    }
    parts.push(start..range.end);
    (parts, ranged)
}

/// Picomatch's default expandRange (parse.js 22–37) sorts token strings and asks RegExp to compile one class.
pub(super) fn expand_glob_range(body: &[u16]) -> Result<GlobNode, CargoGlobError> {
    let mut parts = Vec::new();
    let mut begin = 0;
    let mut index = 0;
    while index + 1 < body.len() {
        if body[index..index + 2] == [46, 46] {
            parts.push(body[begin..index].to_vec());
            index += 2;
            begin = index;
        } else {
            index += 1;
        }
    }
    parts.push(body[begin..].to_vec());
    parts.sort();
    let mut class = vec![91];
    for (index, part) in parts.iter().enumerate() {
        if index > 0 {
            class.push(45);
        }
        class.extend(part);
    }
    class.push(93);
    let parsed = parse_glob_class(&class, &mut 1, false)?;
    if !matches!(parsed, GlobNode::Never) {
        return Ok(parsed);
    }
    // The invalid-range fallback joins escaped arguments with unescaped '..': two JS regex dots, not literal dots.
    let mut nodes = Vec::new();
    for (index, part) in parts.into_iter().enumerate() {
        if index > 0 {
            for _ in 0..2 {
                nodes.push(GlobNode::Class {
                    ranges: vec![(10, 10), (13, 13), (8232, 8233)],
                    negated: true,
                });
            }
        }
        nodes.push(GlobNode::Literal(part));
    }
    Ok(GlobNode::Sequence(nodes))
}

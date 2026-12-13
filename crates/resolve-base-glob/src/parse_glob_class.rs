use super::parse_glob_escape;
use super::read_glob_class;
use super::CargoGlobError;
use super::GlobNode;

pub(super) fn parse_glob_class(
    input: &[u16],
    index: &mut usize,
    glob_rules: bool,
) -> Result<GlobNode, CargoGlobError> {
    let start = *index - 1;
    if glob_rules && input.get(*index) == Some(&93) && !input[*index + 1..].contains(&93) {
        *index += 1;
        if input.get(*index) == Some(&42) {
            *index += 1;
            return Ok(GlobNode::Sequence(vec![
                GlobNode::Literal(vec![91]),
                GlobNode::Repeat {
                    body: Box::new(GlobNode::Literal(vec![93])),
                    minimum: 0,
                    once: false,
                },
            ]));
        }
        return Ok(GlobNode::Literal(vec![91, 93]));
    }
    let mut parsed = read_glob_class(input, *index, glob_rules)?;
    if !parsed.valid {
        *index = parsed.end;
        return Ok(GlobNode::Never);
    }
    if !parsed.closed {
        return Ok(GlobNode::Literal(vec![91]));
    }
    *index = parsed.end + 1;
    if glob_rules
        && parsed.negated
        && !parsed.posix
        && !parsed.ranges.iter().any(|(a, b)| *a <= 47 && 47 <= *b)
    {
        parsed.ranges.push((47, 47));
    }
    let class = GlobNode::Class {
        ranges: parsed.ranges,
        negated: parsed.negated,
    };
    let body = &input[start + 1..parsed.end];
    if !glob_rules
        || parsed.posix
        || body.iter().any(|u| {
            matches!(
                u,
                45 | 42 | 43 | 63 | 46 | 94 | 36 | 123 | 125 | 40 | 124 | 41 | 91 | 93
            )
        })
    {
        return Ok(class);
    }
    let mut literal = vec![GlobNode::Literal(vec![91])];
    let mut at = start + 1;
    while at < parsed.end {
        let unit = input[at];
        at += 1;
        literal.push(if unit == 92 {
            parse_glob_escape(input, &mut at)?
        } else {
            GlobNode::Literal(vec![unit])
        });
    }
    literal.push(GlobNode::Literal(vec![93]));
    Ok(GlobNode::Alternate(vec![
        GlobNode::Sequence(literal),
        class,
    ]))
}

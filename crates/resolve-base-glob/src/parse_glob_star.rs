use super::GlobNode;
use super::defer_glob;
use super::parse_glob_segment;
use super::validate_glob;
use super::CargoGlobError;
use super::GlobParse;

pub(super) fn parse_glob_star(
    input: &[u16],
    index: &mut usize,
    root: bool,
    fastpath: bool,
) -> GlobNode {
    let start = *index;
    while input.get(*index) == Some(&42) {
        *index += 1;
    }
    let segment_start = (start == 0 && root) || (start > 0 && input[start - 1] == 47);
    let two_stars = *index - start == 2;
    if two_stars && (segment_start || start == 0) {
        while input.get(*index..*index + 3) == Some(&[47, 42, 42])
            && input.get(*index + 3).is_none_or(|u| *u == 47)
        {
            *index += 3;
        }
    }
    let globstar =
        two_stars && (segment_start || start == 0) && input.get(*index).is_none_or(|u| *u == 47);
    if globstar && input.get(*index) == Some(&47) {
        *index += 1;
        return GlobNode::Repeat {
            body: Box::new(GlobNode::Sequence(vec![
                GlobNode::Star { globstar: true },
                GlobNode::Literal(vec![47]),
            ])),
            minimum: 0,
            once: true,
        };
    }
    let mut nodes = Vec::new();
    let after_dot =
        start > 0 && input[start - 1] == 46 && (!root || start == 1 || input[start - 2] == 47);
    // Quoted text appends to the preceding token, but a backslash emits a text token (parse.js escape branch).
    let after_quoted_prefix = start > 0
        && input[start - 1] == 34
        && input[..start - 1]
            .iter()
            .rposition(|u| *u == 34)
            .is_some_and(|q| {
                !input[q + 1..start - 1].contains(&92)
                    && ((q == 0 && root) || (q > 0 && input[q - 1] == 47))
            });
    if !fastpath && !globstar && (segment_start || after_dot || after_quoted_prefix) {
        nodes.push(if after_dot {
            GlobNode::NoDotSegment
        } else {
            GlobNode::NoDot
        });
        if *index - start == 1 {
            nodes.push(GlobNode::NonEmpty);
        }
    }
    nodes.push(GlobNode::Star { globstar });
    GlobNode::Sequence(nodes)
}

pub(super) fn parse_glob(
    input: &[u16],
    captures: &mut usize,
    depth: usize,
    grouped: bool,
    fastpath: bool,
) -> Result<GlobNode, CargoGlobError> {
    // The tokenizer ignores backslashes before '.', '/' and ';' (parse.js 676–682); its fastpath preserves them.
    let mut units = Vec::with_capacity(input.len());
    let mut index = 0;
    while index < input.len() {
        if input[index] == 92 && index + 1 < input.len() {
            if fastpath || !matches!(input[index + 1], 46 | 47 | 59) {
                units.push(92);
            }
            index += 1;
        }
        units.push(input[index]);
        index += 1;
    }
    let mut parser = GlobParse::new(&units);
    defer_glob(&mut parser, 0..units.len(), depth, grouped, fastpath);
    let mut nodes = Vec::new();
    while let Some((range, depth, grouped, fastpath)) = parser.requests.get(nodes.len()).cloned() {
        nodes.push(parse_glob_segment(
            &mut parser,
            range,
            depth,
            grouped,
            fastpath,
        )?);
    }
    let mut node = if nodes.len() == 1 {
        nodes.remove(0)
    } else {
        GlobNode::Program(nodes)
    };
    validate_glob(&mut node, captures);
    Ok(node)
}

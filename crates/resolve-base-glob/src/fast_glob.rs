use super::GlobNode;

/// Implement supported `parse.fastpaths` patterns before the ordinary tokenizer; their dot and slash rules differ.
pub(super) fn fast_glob(input: &str) -> Option<GlobNode> {
    if !input.starts_with(['.', '*']) {
        return None;
    }
    let mut pattern = input.strip_prefix("./").unwrap_or(input);
    let mut suffixes = Vec::new();
    let node = loop {
        if let Some(node) = base(pattern) {
            break node;
        }
        let (prefix, extension) = pattern.rsplit_once('.')?;
        if extension.is_empty()
            || !extension
                .bytes()
                .all(|u| u.is_ascii_alphanumeric() || u == b'_')
        {
            return None;
        }
        suffixes.push(extension);
        pattern = prefix;
    };
    let mut suffix = Vec::new();
    for extension in suffixes.into_iter().rev() {
        suffix.push(46);
        suffix.extend(extension.encode_utf16());
    }
    Some(GlobNode::Sequence(vec![
        node,
        GlobNode::Literal(suffix),
        GlobNode::Repeat {
            body: Box::new(GlobNode::Literal(vec![47])),
            minimum: 0,
            once: true,
        },
    ]))
}

fn base(pattern: &str) -> Option<GlobNode> {
    let star = GlobNode::Star { globstar: false };
    let globstar = GlobNode::Star { globstar: true };
    let dot = GlobNode::Literal(vec![46]);
    let slash = GlobNode::Literal(vec![47]);
    let nodes = match pattern {
        "*" => vec![GlobNode::NoDot, GlobNode::NonEmpty, star],
        ".*" => vec![dot, GlobNode::NonEmpty, star],
        "*.*" => vec![GlobNode::NoDot, star.clone(), dot, GlobNode::NonEmpty, star],
        "*/*" => vec![
            GlobNode::NoDot,
            star.clone(),
            slash,
            GlobNode::NonEmpty,
            GlobNode::NoDot,
            star,
        ],
        "**" => vec![GlobNode::NoDot, globstar],
        "**/*" | "**/*.*" | "**/.*" => {
            let mut nodes = vec![GlobNode::Repeat {
                body: Box::new(GlobNode::Sequence(vec![GlobNode::NoDot, globstar, slash])),
                minimum: 0,
                once: true,
            }];
            if pattern == "**/.*" {
                nodes.extend([dot, GlobNode::NonEmpty, star]);
            } else if pattern == "**/*.*" {
                nodes.extend([GlobNode::NoDot, star.clone(), dot, GlobNode::NonEmpty, star]);
            } else {
                nodes.extend([GlobNode::NoDot, GlobNode::NonEmpty, star]);
            }
            nodes
        }
        _ => return None,
    };
    Some(GlobNode::Sequence(nodes))
}

/// parse.js 606 uses a second, simpler fast path when no structural tokens occur.
pub(super) fn token_fastpath(input: &[u16]) -> bool {
    !matches!(input.first(), Some(42 | 33))
        && !input
            .iter()
            .any(|u| matches!(u, 47 | 40 | 41 | 91 | 93 | 123 | 125 | 34))
}

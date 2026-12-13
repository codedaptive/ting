//! `blank_dart_code`: Dart source with comments and string contents blanked.

use resolve_dart_lexer::is_word_char;

/// A string literal being read: its quote, whether it is tripled, and whether it is raw (`r'…'`: no escapes, no
/// `${…}`).
#[derive(Clone, Copy)]
struct Literal {
    quote: u8,
    triple: bool,
    raw: bool,
}

/// The walk's state: the code written so far, the literal it is in, and the literals an open `${…}` returns to, each
/// with the brace depth around it.
struct Walk<'a> {
    src: &'a [u8],
    out: Vec<u8>,
    literal: Option<Literal>,
    outer: Vec<(Literal, usize)>,
    depth: usize,
}

/// Dart source with comments and string contents blanked, offsets kept (fork `blankDartCode`,
/// `name-matcher.ts:5484-5554`): a literal keeps its quotes, and an interpolation's code (`'${a.b()}'`) stays, so a
/// chain inside one reads like any other. Newlines stay. The walk is over bytes: a blanked character becomes as many
/// spaces as it has bytes, so byte offsets hold where the fork's UTF-16 offsets do.
pub(crate) fn blank_dart_code(source: &str) -> String {
    let mut walk = Walk { src: source.as_bytes(), out: source.as_bytes().to_vec(), literal: None, outer: Vec::new(), depth: 0 };
    let mut i = 0;
    while i < walk.src.len() {
        i = match walk.literal {
            Some(literal) => in_literal(&mut walk, i, literal),
            None => in_code(&mut walk, i),
        };
    }
    // Every blanked span covers whole characters (an escape's first byte aside, whose character's other bytes are
    // blanked as literal content next), so the bytes stay UTF-8 and nothing is replaced.
    String::from_utf8_lossy(&walk.out).into_owned()
}

/// One step inside a literal at `i`; where the walk goes on.
fn in_literal(walk: &mut Walk<'_>, i: usize, literal: Literal) -> usize {
    let c = walk.src[i];
    if !literal.raw && c == b'\\' {
        blank(&mut walk.out, i, i + 2);
        return i + 2;
    }
    if !literal.raw && c == b'$' && walk.src.get(i + 1) == Some(&b'{') {
        blank(&mut walk.out, i, i + 2);
        walk.outer.push((literal, walk.depth));
        walk.literal = None;
        walk.depth = 0;
        return i + 2;
    }
    let width = if literal.triple { 3 } else { 1 };
    if walk.src[i..].starts_with(&[literal.quote; 3][..width]) {
        walk.literal = None;
        return i + width;
    }
    if !literal.triple && c == b'\n' {
        walk.literal = None;
        return i + 1;
    }
    blank(&mut walk.out, i, i + 1);
    i + 1
}

/// One step in code at `i`: a comment is blanked, a quote opens a literal, and inside an interpolation the `}` that
/// closes it returns to its literal. Where the walk goes on.
fn in_code(walk: &mut Walk<'_>, i: usize) -> usize {
    let src = walk.src;
    let c = src[i];
    let next = src.get(i + 1).copied();
    if c == b'/' && next == Some(b'/') {
        let stop = src[i..].iter().position(|&b| b == b'\n').map_or(src.len(), |eol| i + eol);
        blank(&mut walk.out, i, stop);
        return stop;
    }
    if c == b'/' && next == Some(b'*') {
        let stop = block_comment_end(src, i);
        blank(&mut walk.out, i, stop);
        return stop;
    }
    if c == b'\'' || c == b'"' {
        let triple = src[i..].starts_with(&[c, c, c]);
        // `r'…'` is raw unless the `r` ends a longer word (`bar'…'` is no raw literal).
        let raw = i >= 1 && src[i - 1] == b'r' && !(i >= 2 && is_word_char(src[i - 2]));
        walk.literal = Some(Literal { quote: c, triple, raw });
        return i + if triple { 3 } else { 1 };
    }
    if walk.outer.is_empty() {
        return i + 1;
    }
    if c == b'{' {
        walk.depth += 1;
    } else if c == b'}' && walk.depth == 0 {
        blank(&mut walk.out, i, i + 1);
        if let Some((literal, depth)) = walk.outer.pop() {
            walk.literal = Some(literal);
            walk.depth = depth;
        }
    } else if c == b'}' {
        walk.depth -= 1;
    }
    i + 1
}

/// Where the block comment opening at `i` ends, past its `*/`; nested comments count, as Dart's do.
fn block_comment_end(src: &[u8], i: usize) -> usize {
    let mut nest = 1;
    let mut j = i + 2;
    while j < src.len() && nest > 0 {
        match (src[j], src.get(j + 1)) {
            (b'/', Some(b'*')) => (nest, j) = (nest + 1, j + 2),
            (b'*', Some(b'/')) => (nest, j) = (nest - 1, j + 2),
            _ => j += 1,
        }
    }
    j
}

/// Blank `out[from..to]` (clipped to its end), newlines and carriage returns kept.
fn blank(out: &mut [u8], from: usize, to: usize) {
    let to = to.min(out.len());
    for b in out[from.min(to)..to].iter_mut().filter(|b| **b != b'\n' && **b != b'\r') {
        *b = b' ';
    }
}

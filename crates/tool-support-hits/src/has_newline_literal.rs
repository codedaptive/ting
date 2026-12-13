use std::iter::Peekable;
use std::str::Chars;

type Scan<'a> = Peekable<Chars<'a>>;

/// Whether a pattern the regex crate accepts holds a literal line feed, which ripgrep refuses as
/// a line terminator in a pattern. ripgrep strips the line feed from a class with other members
/// (`\s`, `[a\n]`, `[^a]`), so only a lone `\n`, `\x0A`, `\u{A}`, a raw newline outside `(?x)`
/// or a class of nothing but line feeds counts. This reads the pattern's text where ripgrep reads
/// its parsed form, so three shapes differ: a negated class or a class set operation that leaves
/// only the line feed (`[^\x00-\x09\x0B-\x{10FFFF}]`, `[\n&&\n]`) answers false where ripgrep
/// refuses; an alternation of single characters (`a|\n`, which the parser merges into a class)
/// and a line feed under a zero-count repeat (`\n{0}`, `[\n]{0}`, `(\n){0}`, which the parser
/// drops) answer true where ripgrep searches.
pub(crate) fn has_newline_literal(pattern: &str) -> bool {
    let mut chars = pattern.chars().peekable();
    let mut verbose = false;
    let mut groups = Vec::new();
    while let Some(c) = chars.next() {
        match c {
            '\\' if escape_is_newline(&mut chars) => return true,
            '[' if class_is_newline(&mut chars, verbose) => return true,
            '(' => {
                let (scoped, inner) = open_group(&mut chars, verbose);
                if scoped {
                    groups.push(verbose);
                }
                verbose = inner;
            }
            ')' => verbose = groups.pop().unwrap_or(false),
            '#' if verbose => {
                chars.by_ref().find(|c| *c == '\n');
            }
            '\n' if !verbose => return true,
            _ => {}
        }
    }
    false
}

/// After `(`: whether the group opens a scope (a bare `(?flags)` sets flags for the rest of the
/// enclosing one instead), and the `x` flag inside it.
fn open_group(chars: &mut Scan, verbose: bool) -> (bool, bool) {
    if chars.next_if_eq(&'?').is_none() {
        return (true, verbose);
    }
    if chars.next_if(|c| *c == 'P' || *c == '<').is_some() {
        chars.by_ref().find(|c| *c == '>');
        return (true, verbose);
    }
    let mut on = true;
    let mut inner = verbose;
    for c in chars.by_ref() {
        match c {
            '-' => on = false,
            'x' => inner = on,
            ':' => return (true, inner),
            ')' => return (false, inner),
            _ => {}
        }
    }
    (false, inner)
}

/// After `\`: whether the escape stands for the line feed. Classes, assertions and other
/// characters are consumed whole and answer false.
fn escape_is_newline(chars: &mut Scan) -> bool {
    match chars.next() {
        Some('n') => true,
        Some('x') => hex_is_newline(chars, 2),
        Some('u') => hex_is_newline(chars, 4),
        Some('U') => hex_is_newline(chars, 8),
        Some(c @ ('p' | 'P' | 'b' | 'B')) => {
            if chars.next_if_eq(&'{').is_some() {
                chars.by_ref().find(|c| *c == '}');
            } else if c == 'p' || c == 'P' {
                chars.next();
            }
            false
        }
        Some(c) => c == '\n',
        None => false,
    }
}

/// A hex escape's digits, braced or exactly `digits` long: whether they name U+000A.
fn hex_is_newline(chars: &mut Scan, digits: usize) -> bool {
    let text: String = if chars.next_if_eq(&'{').is_some() {
        chars.by_ref().take_while(|c| *c != '}').collect()
    } else {
        chars.by_ref().take(digits).collect()
    };
    u32::from_str_radix(&text, 16) == Ok(0x0a)
}

/// After `[`: whether every member of the class is the line feed (the regex parser then reduces
/// it to that literal). A negated class or one with a set operation answers false.
fn class_is_newline(chars: &mut Scan, verbose: bool) -> bool {
    let mut only_newline = chars.next_if_eq(&'^').is_none();
    let mut first = true;
    while let Some(c) = chars.next() {
        let member = match c {
            ']' if !first => return only_newline,
            '[' => nested_is_newline(chars, verbose),
            '\\' => escape_is_newline(chars),
            '&' | '~' | '-' if chars.next_if_eq(&c).is_some() => false,
            // A range's end is the next member; its start was already counted.
            '-' if !first && chars.peek() != Some(&']') => continue,
            c if verbose && c.is_whitespace() => continue,
            c => c == '\n',
        };
        first = false;
        only_newline &= member;
    }
    false
}

/// After a `[` inside a class: an ASCII class such as `[:alpha:]`, or a nested class.
fn nested_is_newline(chars: &mut Scan, verbose: bool) -> bool {
    if chars.next_if_eq(&':').is_none() {
        return class_is_newline(chars, verbose);
    }
    while let Some(c) = chars.next() {
        if c == ':' && chars.next_if_eq(&']').is_some() {
            break;
        }
    }
    false
}

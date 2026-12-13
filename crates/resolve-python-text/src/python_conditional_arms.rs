//! The two arms of a top-level Python conditional expression.

use ::resolve_base::python::text::python_string_close;

/// The arms of a top-level `A if c else B`, each trimmed, or `None` when `raw` is not one (fork
/// `pythonConditionalArms`, name-matcher.ts:27974-27994). `if` and `else` count only at bracket depth 0, after a
/// whitespace character and followed by one; string literals are skipped (a backslash in one skips the next
/// character), so a keyword inside brackets or a string does not count.
pub fn python_conditional_arms(raw: &str) -> Option<(String, String)> {
    let chars: Vec<char> = raw.chars().collect();
    let mut depth: i32 = 0;
    let mut if_at: Option<usize> = None;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' || c == '\'' {
            let (close, q) = python_string_close(&chars, i);
            i = close + q;
            continue;
        }
        let next = arm_depth(c, depth);
        if next == depth && depth == 0 && i > 0 && chars[i - 1].is_whitespace() {
            if let Some(arms) = keyword(&chars, i, &mut if_at) {
                return Some(arms);
            }
        }
        depth = next;
        i += 1;
    }
    None
}

/// The depth after `c` (fork name-matcher.ts:27984-27985): unlike `python_bracket_depth`, a closing bracket may take
/// it below 0, after which no keyword counts.
fn arm_depth(c: char, depth: i32) -> i32 {
    match c {
        '(' | '[' | '{' => depth + 1,
        ')' | ']' | '}' => depth - 1,
        _ => depth,
    }
}

/// At a top-level word start `i` (fork name-matcher.ts:27987-27990): the first `if` is noted in `if_at`; an `else`
/// after it gives the arms, the text before the `if` and the text after the `else`, each trimmed.
fn keyword(chars: &[char], i: usize, if_at: &mut Option<usize>) -> Option<(String, String)> {
    let text = |from: usize, to: usize| chars[from..to].iter().collect::<String>().trim().to_string();
    match *if_at {
        None if keyword_at(chars, i, "if") => {
            *if_at = Some(i);
            None
        }
        Some(start) if keyword_at(chars, i, "else") => Some((text(0, start), text(i + 4, chars.len()))),
        _ => None,
    }
}

/// Whether `word` starts at `i` and a whitespace character follows it (the fork's `/^if\s/`, `/^else\s/`).
fn keyword_at(chars: &[char], i: usize, word: &str) -> bool {
    let w: Vec<char> = word.chars().collect();
    chars.get(i..i + w.len()) == Some(&w[..]) && chars.get(i + w.len()).is_some_and(|c| c.is_whitespace())
}

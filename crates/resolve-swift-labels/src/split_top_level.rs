//! `split_top_level`: split an argument or parameter list at its top-level commas.

/// Where the generic argument list the `<` at `at` opens closes: the index of its `>`, or `None` when the `<` compares
/// or shifts. A generic `<` is written right after a name, and its `>` comes before the bracket around it closes (fork
/// `cppTemplateArgumentsEnd`).
fn generic_arguments_end(text: &[char], at: usize) -> Option<usize> {
    let before = at.checked_sub(1).map(|i| text[i]);
    if !before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    if matches!(text.get(at + 1), Some('<' | '=')) {
        return None;
    }
    let (mut angles, mut others) = (0usize, 0i64);
    let mut i = at;
    while i < text.len() {
        let ch = text[i];
        if ch == '"' || ch == '\'' {
            i = quoted_end(text, i);
        } else if matches!(ch, '(' | '[' | '{') {
            others += 1;
        } else if matches!(ch, ')' | ']' | '}') {
            others -= 1;
            if others < 0 {
                return None;
            }
        } else if others == 0 && ch == '<' {
            angles += 1;
        } else if others == 0 && ch == '>' && i > 0 && text[i - 1] != '-' {
            angles -= 1;
            if angles == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

/// The index of the quote closing the literal the quote at `open` starts (or the last index).
fn quoted_end(text: &[char], open: usize) -> usize {
    let mut j = open + 1;
    while j < text.len() && text[j] != text[open] {
        j += if text[j] == '\\' { 2 } else { 1 };
    }
    j.min(text.len().saturating_sub(1))
}

/// `a, f(b, c), d<e, f>` split at its top-level commas, each piece trimmed (fork `splitCppTopLevel`): brackets and
/// generic argument lists hold their commas, and a quoted literal is copied whole. An empty last piece is dropped.
pub fn split_top_level(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut closes: Vec<usize> = Vec::new();
    let mut cur = String::new();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '"' || ch == '\'' {
            let end = quoted_end(&chars, i);
            cur.extend(&chars[i..=end]);
            i = end + 1;
            continue;
        }
        if matches!(ch, '(' | '[' | '{') {
            depth += 1;
        } else if matches!(ch, ')' | ']' | '}') {
            depth = depth.saturating_sub(1);
        } else if ch == '<' {
            if let Some(end) = generic_arguments_end(&chars, i) {
                closes.push(end);
            }
        } else if ch == '>' && closes.last() == Some(&i) {
            closes.pop();
        }
        if ch == ',' && depth == 0 && closes.is_empty() {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(ch);
        }
        i += 1;
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

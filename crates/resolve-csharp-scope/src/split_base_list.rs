//! `split_base_list`: a base list's items, split at its top-level commas.

/// Past the quoted literal opening at `at`: the index of its closing quote, or past the end (fork
/// `name-matcher.ts`'s quote skip in `splitCppTopLevel` and `cppTemplateArgumentsEnd`).
fn quote_end(text: &[char], at: usize) -> usize {
    let mut j = at + 1;
    while j < text.len() && text[j] != text[at] {
        j += if text[j] == '\\' { 2 } else { 1 };
    }
    j
}

/// Fork `cppTemplateArgumentsEnd`: where the argument list opening with the `<` at `at` closes, when that `<` follows a
/// word character and is not `<<` or `<=`; brackets inside it and literals do not count, nor a `->`'s `>`.
fn template_arguments_end(text: &[char], at: usize) -> Option<usize> {
    let after_word = at.checked_sub(1).is_some_and(|p| text[p].is_ascii_alphanumeric() || text[p] == '_');
    if !after_word || matches!(text.get(at + 1), Some('<' | '=')) {
        return None;
    }
    let (mut angles, mut others) = (0usize, 0usize);
    let mut i = at;
    while i < text.len() {
        match text[i] {
            '"' | '\'' => i = quote_end(text, i),
            '(' | '[' | '{' => others += 1,
            ')' | ']' | '}' => others = others.checked_sub(1)?,
            _ if others > 0 => {}
            '<' => angles += 1,
            '>' if i == 0 || text[i - 1] != '-' => {
                angles = angles.saturating_sub(1);
                if angles == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Fork `splitCppTopLevel`, which `csharpAncestorNames` splits a base list with (`name-matcher.ts:8299`): the trimmed
/// items of `text` between commas outside brackets, template argument lists and quoted literals; an empty item is kept
/// except the last.
pub(crate) fn split_base_list(text: &str) -> Vec<String> {
    let text: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut depth = 0usize;
    // Where each argument list open around the current character closes.
    let mut closes: Vec<usize> = Vec::new();
    let mut cur = String::new();
    let mut i = 0;
    while i < text.len() {
        let ch = text[i];
        if ch == '"' || ch == '\'' {
            let j = quote_end(&text, i);
            cur.extend(&text[i..text.len().min(j + 1)]);
            i = j + 1;
            continue;
        }
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            '<' => closes.extend(template_arguments_end(&text, i)),
            '>' if closes.last() == Some(&i) => {
                closes.pop();
            }
            _ => {}
        }
        if ch == ',' && depth == 0 && closes.is_empty() {
            out.push(cur.trim().to_owned());
            cur.clear();
        } else {
            cur.push(ch);
        }
        i += 1;
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_owned());
    }
    out
}

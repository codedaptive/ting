//! `angle_arguments`: the first `<…>` of a text, split at its top-level commas.

/// The arguments of the first `<…>` in `text`, trimmed, split at the commas at its own level (fork `angleArguments`);
/// empty when there is no `<`. An unclosed list runs to the text's end.
pub(crate) fn angle_arguments(text: &str) -> Vec<String> {
    let Some(open) = text.find('<') else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut depth = 0u32;
    let mut cur = String::new();
    for ch in text[open + 1..].chars() {
        if ch == '<' {
            depth += 1;
        } else if ch == '>' {
            if depth == 0 {
                break;
            }
            depth -= 1;
        }
        if ch == ',' && depth == 0 {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(ch);
        }
    }
    out.push(cur);
    out.into_iter().map(|a| a.trim().to_string()).collect()
}

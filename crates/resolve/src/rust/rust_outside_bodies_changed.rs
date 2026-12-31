use super::rust_nodes_changed;
use crate::DefinitionChange;
use ::strip_comments::blank_rust_code;

pub(crate) fn rust_outside_bodies_changed(change: &DefinitionChange, current: &str) -> bool {
    let Some(before) = &change.before_text else {
        return true;
    };
    rust_nodes_changed(&change.before, &change.after) || outside(before) != outside(current)
}

fn word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn tokens(source: &str) -> (Vec<usize>, Vec<&str>) {
    let masked = blank_rust_code(source);
    let mut code = masked.trim_start();
    let mut positions = Vec::new();
    let mut result = Vec::new();
    while let Some(first) = code.chars().next() {
        let start = source.len() - code.len();
        let end = match first {
            '\'' if !code.starts_with("' ") => 1,
            '"' | '\'' => code[1..].find(first).map_or(code.len(), |i| i + 2),
            c if word(c) => code.find(|c| !word(c)).unwrap_or(code.len()),
            _ => first.len_utf8(),
        };
        positions.push(start);
        result.push(&source[start..start + end]);
        code = code[end..].trim_start();
    }
    (positions, result)
}

fn item_keyword(token: &str) -> bool {
    matches!(token, "impl" | "trait" | "struct" | "enum" | "union" | "type" | "mod"
        | "macro_rules" | "static" | "const" | "extern" | "fn")
}

fn holds_item(tokens: &[&str]) -> bool {
    tokens.windows(2).any(|pair| {
        pair[0] != "'" && (item_keyword(pair[1]) || pair[1] == "use")
    })
}

fn holds_path_call(tokens: &[&str]) -> bool {
    (0..tokens.len()).any(|i| {
        let [":", ":", name, tail @ ..] = &tokens[i..] else {
            return false;
        };
        if !name.starts_with(|c: char| c == '_' || c.is_alphabetic()) {
            return false;
        }
        match tail {
            [":", ":", "<", ..] => group_len(&tail[2..], ">").is_some_and(|n| tail.get(2 + n) == Some(&"(")),
            _ => tail.starts_with(&["("]),
        }
    })
}

fn plain(tokens: &[&str], raw: &str) -> bool {
    !holds_item(tokens) && !holds_path_call(tokens) && !raw.lines().any(|line| {
        let text = line.trim_start();
        let first = &text[..text.len() - text.trim_start_matches(word).len()];
        item_keyword(first) || matches!(first, "pub" | "unsafe")
    })
}

fn macro_len(input: &[&str]) -> Option<usize> {
    let ["macro_rules", "!", _, open, ..] = input else {
        return None;
    };
    let close = match *open {
        "{" => "}",
        "(" => ")",
        "[" => "]",
        _ => return None,
    };
    Some(3 + group_len(&input[3..], close).unwrap_or(input.len() - 3))
}

fn outside(code: &str) -> Vec<&str> {
    let (positions, input) = tokens(code);
    let mut result = Vec::new();
    let mut keep_from = 0;
    let mut i = 0;
    while i < input.len() {
        let rest = &input[i..];
        if let Some(len) = macro_len(rest) {
            i += len;
            continue;
        }
        let range = match rest {
            ["fn", name, ..] if *name != "(" && !input[..i].ends_with(&["r", "#"]) => body(rest),
            _ => None,
        };
        if let Some((start, end)) = range {
            let open = positions[i + start];
            let after = positions[i + end - 1] + 1;
            if plain(&rest[start..end], &code[open + 1..after - 1]) {
                result.push(&code[keep_from..open]);
                keep_from = after;
            }
            i += end;
            continue;
        }
        i += 1;
    }
    result.push(&code[keep_from..]);
    result
}

fn body(input: &[&str]) -> Option<(usize, usize)> {
    let mut i = 2;
    let mut angles = 0usize;
    while i < input.len() {
        i += match input[i] {
            ";" | "}" => return None,
            "(" => group_len(&input[i..], ")")?,
            "[" => group_len(&input[i..], "]")?,
            "{" if angles > 0 => group_len(&input[i..], "}")?,
            "{" => return Some((i, i + group_len(&input[i..], "}")?)),
            "<" => {
                angles += 1;
                1
            }
            ">" if input[i - 1] != "-" => {
                angles = angles.saturating_sub(1);
                1
            }
            _ => 1,
        };
    }
    None
}

fn group_len(input: &[&str], close: &str) -> Option<usize> {
    let mut depth = 0;
    for (i, &token) in input.iter().enumerate() {
        if token == input[0] {
            depth += 1;
        } else if token == close && !(token == ">" && input[i - 1] == "-") {
            depth -= 1;
            if depth == 0 {
                return Some(i + 1);
            }
        }
    }
    None
}

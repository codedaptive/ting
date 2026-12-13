//! Render a proven condition without ambiguous disjunctions or compound negations.
use crate::BranchGuard;
use regex::Regex;
pub fn branch_guard_label(guard: &BranchGuard) -> Result<String, String> {
    let text = &guard.text;
    if !guard.negated {
        return Ok(if top_or(text) { format!("({text})") } else { text.clone() });
    }
    if let Some(rest) = text.strip_prefix('!').filter(|s| !s.starts_with('=')) {
        if simple(rest)? {
            return Ok(rest.into());
        }
    }
    if let Some(rest) = text.strip_prefix("not ") {
        if simple(rest.trim())? {
            return Ok(rest.trim().into());
        }
    }
    let compound = Regex::new(r"&&|\|\||\band\b|\bor\b|\?").map_err(|e| e.to_string())?;
    if !compound.is_match(text) && !top_or(text) {
        let comparison = Regex::new(r"^([^=!<>]+?)\s*(===|!==|==|!=|\bis not\b|\bis\b)\s*([^=!<>]+)$")
            .map_err(|e| e.to_string())?;
        if let Some(c) = comparison.captures(text) {
            let op = match &c[2] {
                "===" => "!==",
                "!==" => "===",
                "==" => "!=",
                "!=" => "==",
                "is" => "is not",
                "is not" => "is",
                _ => return Err("unrecognized branch comparison".into()),
            };
            return Ok(format!("{} {op} {}", c[1].trim(), c[3].trim()));
        }
    }
    Ok(if simple(text)? { format!("!{text}") } else { format!("!({text})") })
}
fn top_or(text: &str) -> bool {
    let mut chars = text.chars().peekable();
    let mut depth = 0usize;
    let mut quote = None;
    while let Some(ch) = chars.next() {
        if let Some(q) = quote {
            if ch == '\\' {
                chars.next();
            } else if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' | '`' => quote = Some(ch),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            '|' if depth == 0 && chars.peek() == Some(&'|') => return true,
            _ => {}
        }
    }
    false
}
fn simple(text: &str) -> Result<bool, String> {
    if Regex::new(r"[=<>]|\s(?:&&|\|\||and|or)\s").map_err(|e| e.to_string())?.is_match(text) {
        return Ok(false);
    }
    let re = Regex::new(r"(?s)^(?-u:[\w$.?!]+)(\(.*\))?$").map_err(|e| e.to_string())?;
    let Some(c) = re.captures(text) else {
        return Ok(false);
    };
    let Some(call) = c.get(1) else {
        return Ok(true);
    };
    let mut depth = 0i32;
    for (i, ch) in call.as_str().char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 && i + 1 < call.len() {
                    return Ok(false);
                }
            }
            _ => {}
        }
    }
    Ok(depth == 0)
}

//! Attribute source using final markdown, not the renderer's pre-truncation accounting.
use std::collections::HashMap;
pub fn attribute_source_bytes(text: &str) -> HashMap<String, usize> {
    let mut out = HashMap::new();
    let mut current: Option<&str> = None;
    let mut in_fence = false;
    let mut acc = Vec::new();
    let flush = |out: &mut HashMap<String, usize>, current: Option<&str>, acc: &mut Vec<&str>| {
        if let Some(path) = current.filter(|_| !acc.is_empty()) {
            *out.entry(path.into()).or_default() += acc.join("\n").encode_utf16().count();
        }
        acc.clear();
    };
    for line in text.split('\n') {
        if !in_fence {
            if let Some(rest) = line.strip_prefix("**`") {
                if let Some((path, _)) = rest.split_once("`**") {
                    current = Some(path);
                    continue;
                }
            }
            if current.is_some() && line.starts_with("```") {
                in_fence = true;
            }
        } else if line == "```" {
            in_fence = false;
            flush(&mut out, current, &mut acc);
        } else {
            acc.push(line);
        }
    }
    if in_fence {
        flush(&mut out, current, &mut acc);
    }
    out
}

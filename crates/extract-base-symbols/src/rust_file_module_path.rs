//! File-local guess for crate paths; Cargo manifests and #[path] attributes are not read.

pub(super) fn rust_file_module_path(path: &str) -> Vec<String> {
    let components: Vec<&str> = path.split(['/', '\\']).collect();
    let Some(src) = components.iter().rposition(|part| *part == "src") else {
        return Vec::new();
    };
    let mut parts: Vec<String> = components[src + 1..].iter().map(|part| part.to_string()).collect();
    if let Some(last) = parts.last_mut() {
        *last = last.strip_suffix(".rs").unwrap_or(last).to_string();
    }
    if (parts.len() == 1 && matches!(parts[0].as_str(), "lib" | "main")) || (parts.len() > 1 && parts[0] == "bin") {
        return Vec::new();
    }
    if parts.last().is_some_and(|last| last == "mod") {
        parts.pop();
    }
    parts
}

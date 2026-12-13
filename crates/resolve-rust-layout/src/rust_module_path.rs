//! `rust_module_path`: a file's crate-relative module names for fallback type lookup.

pub fn rust_module_path(file: &str) -> Vec<&str> {
    let parts: Vec<&str> = file.split('/').collect();
    let start = parts
        .iter()
        .rposition(|p| matches!(*p, "src" | "tests" | "examples" | "benches"))
        .map_or(0, |i| i + 1);
    let mut path = parts[start..].to_vec();
    if let Some(last) = path.pop() {
        let name = last.trim_end_matches(".rs");
        if !matches!(name, "mod" | "main" | "lib") {
            path.push(name);
        }
    }
    path
}

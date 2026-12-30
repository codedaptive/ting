use std::fs;
use std::path::Path;

pub fn jin_ignored_paths(target: &str) -> Vec<String> {
    let jin =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/jin.toml"))
            .unwrap();
    let target = format!("--test {target} ");
    jin.lines()
        .filter(|line| {
            line.starts_with("run") && line.contains("--ignored --exact") && line.contains(&target)
        })
        .filter_map(|line| {
            line.trim_end()
                .trim_end_matches('"')
                .split_whitespace()
                .last()
        })
        .map(str::to_string)
        .collect()
}

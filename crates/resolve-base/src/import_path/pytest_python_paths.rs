use super::declared_root_dir::declared_root_dir;
use super::ini_tables::ini_tables;
use crate::cached_regex::cached_regex;
use crate::paths::join_path;

pub(crate) fn pytest_python_paths(
    service: &str,
    read: &dyn Fn(&str) -> Option<String>,
) -> Vec<String> {
    let mut roots = Vec::new();
    for (file, section) in [
        ("pyproject.toml", "tool.pytest.ini_options"),
        ("pytest.ini", "pytest"),
        ("tox.ini", "pytest"),
        ("setup.cfg", "tool:pytest"),
    ] {
        let Some(content) = read(&join_path(service, file)) else {
            continue;
        };
        for (table, body) in ini_tables(&content) {
            if table != section {
                continue;
            }
            let items = if file == "pyproject.toml" {
                toml_items(&body)
            } else {
                ini_items(&body)
            };
            for root in items.into_iter().filter_map(|dir| declared_root_dir(service, dir)) {
                if !roots.contains(&root) {
                    roots.push(root);
                }
            }
        }
    }
    roots
}

fn toml_items(body: &str) -> Vec<&str> {
    let pattern = r#"(?m)^[ \t]*pythonpath[ \t]*=[ \t]*(?:\[([^\]]*)\]|"([^"\n]*)"|'([^'\n]*)')"#;
    let Some(value) = cached_regex(pattern).and_then(|re| re.captures(body)) else {
        return Vec::new();
    };
    if let Some(array) = value.get(1) {
        let Some(item) = cached_regex(r#"#[^\n]*|"([^"\n]*)"|'([^'\n]*)'"#) else {
            return Vec::new();
        };
        return item
            .captures_iter(array.as_str())
            .filter_map(|m| m.get(1).or_else(|| m.get(2)))
            .map(|m| m.as_str())
            .collect();
    }
    value.get(2).or_else(|| value.get(3)).into_iter()
        .flat_map(|m| m.as_str().split_whitespace())
        .collect()
}

fn ini_items(body: &str) -> Vec<&str> {
    let mut lines = body.lines().filter(|line| {
        let text = line.trim();
        !text.is_empty() && !text.starts_with(['#', ';'])
    });
    for line in lines.by_ref() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() != "pythonpath" {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        return std::iter::once(value)
            .chain(lines.take_while(|s| s.len() - s.trim_start().len() > indent))
            .flat_map(str::split_whitespace)
            .collect();
    }
    Vec::new()
}

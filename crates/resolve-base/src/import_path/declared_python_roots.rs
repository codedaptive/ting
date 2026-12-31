use super::declared_root_dir::declared_root_dir;
use super::ini_tables::ini_tables;
use crate::cached_regex::cached_regex;
use crate::paths::join_path;

pub(crate) fn declared_python_roots(
    service: &str,
    read: &dyn Fn(&str) -> Option<String>,
) -> Vec<String> {
    let mut roots = Vec::new();
    for file in ["pyproject.toml", "setup.cfg"] {
        let Some(content) = read(&join_path(service, file)) else {
            continue;
        };
        for (table, body) in ini_tables(&content) {
            roots.extend(
                package_dirs(file, &table, &body)
                    .into_iter()
                    .filter_map(|dir| declared_root_dir(service, dir)),
            );
        }
    }
    roots
}

fn package_dirs<'a>(file: &str, table: &str, body: &'a str) -> Vec<&'a str> {
    let pattern = match (file, table) {
        ("pyproject.toml", "tool.setuptools.packages.find") => r"(?m)^\s*where\s*=\s*\[([^\]]*)\]",
        ("pyproject.toml", "tool.setuptools.package-dir") => r#"(?m)^\s*["']{2}\s*=\s*["']([^"']+)["']"#,
        ("pyproject.toml", "tool.setuptools") => r#"package-dir\s*=\s*\{[^}]*?["']{2}\s*=\s*["']([^"']+)["']"#,
        ("pyproject.toml", "tool.poetry") => r"(?ms)^\s*packages\s*=\s*\[(.*?)\]\s*$",
        ("pyproject.toml", "tool.hatch.build.targets.wheel") => r"(?m)^\s*packages\s*=\s*\[([^\]]*)\]",
        ("setup.cfg", "options") => r"(?m)^\s*package_dir\s*=\s*(?:\n\s+)?=\s*(\S+)\s*$",
        ("setup.cfg", "options.packages.find") => r"(?m)^\s*where\s*=\s*(\S+)\s*$",
        _ => return Vec::new(),
    };
    let Some(value) = cached_regex(pattern).and_then(|re| re.captures(body)?.get(1)) else {
        return Vec::new();
    };
    package_items(table, value.as_str())
}

fn package_items<'a>(table: &str, value: &'a str) -> Vec<&'a str> {
    match table {
        "tool.setuptools.packages.find" => value.split(',').collect(),
        "tool.poetry" => {
            let Some(from) = cached_regex(r#"\bfrom\s*=\s*["']([^"']+)["']"#) else {
                return Vec::new();
            };
            from.captures_iter(value).map(|m| m.extract::<1>().1[0]).collect()
        }
        "tool.hatch.build.targets.wheel" => value
            .split(',')
            .filter_map(|item| item.trim().trim_matches(['"', '\'']).rsplit_once('/'))
            .map(|(parent, _)| parent)
            .collect(),
        _ => vec![value],
    }
}

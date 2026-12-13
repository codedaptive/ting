//! A line scanner that makes the nodes an extractor would for the small TypeScript fixtures of these tests: top-level
//! functions, arrow-function constants, classes and constants, `export` and `export default` flags, and a component
//! for each Svelte or Vue file. It reads nothing else; a fixture that needs more declares its node by hand.

use regex::Regex;
use ::shared_model::Language;
use ::shared_model::NodeKind;

/// A declaration found at the start of a line.
pub struct Found {
    pub kind: NodeKind,
    pub name: String,
    pub line: u32,
    pub exported: bool,
}

/// The language of a source file, from its extension.
pub fn language_of(path: &str) -> Language {
    match path.rsplit('.').next().unwrap_or("") {
        "ts" | "mts" | "cts" => Language::Typescript,
        "tsx" => Language::Tsx,
        "js" | "mjs" | "cjs" => Language::Javascript,
        "jsx" => Language::Jsx,
        "svelte" => Language::Svelte,
        "vue" => Language::Vue,
        "astro" => Language::Astro,
        other => panic!("fixture file with no language: {path} ({other})"),
    }
}

/// The top-level declarations of `content`, in order. A `.svelte` or `.vue` file has one `Component`, named for the file.
pub fn scan(path: &str, content: &str) -> Vec<Found> {
    let function =
        Regex::new(r"^(export\s+)?(default\s+)?(declare\s+)?(async\s+)?function\s*\*?\s*(\w+)")
            .unwrap();
    let class =
        Regex::new(r"^(export\s+)?(default\s+)?(declare\s+)?(abstract\s+)?class\s+(\w+)").unwrap();
    let binding =
        Regex::new(r"^(export\s+)?(const|let|var)\s+([\w$]+)\s*(?::[^=]+)?=\s*(.*)").unwrap();
    let mut out = Vec::new();
    if path.ends_with(".svelte") || path.ends_with(".vue") {
        let stem = path.rsplit('/').next().unwrap().split('.').next().unwrap();
        out.push(Found {
            kind: NodeKind::Component,
            name: stem.into(),
            line: 1,
            exported: true,
        });
    }
    for (i, text) in content.lines().enumerate() {
        let line = i as u32 + 1;
        if let Some(c) = function.captures(text) {
            out.push(Found {
                kind: NodeKind::Function,
                name: c[5].into(),
                line,
                exported: c.get(1).is_some(),
            });
        } else if let Some(c) = class.captures(text) {
            out.push(Found {
                kind: NodeKind::Class,
                name: c[5].into(),
                line,
                exported: c.get(1).is_some(),
            });
        } else if let Some(c) = binding.captures(text) {
            let rhs = c[4].trim_start();
            let callable = rhs.contains("=>") || rhs.starts_with("function");
            let kind = if callable {
                NodeKind::Function
            } else {
                NodeKind::Constant
            };
            out.push(Found {
                kind,
                name: c[3].into(),
                line,
                exported: c.get(1).is_some(),
            });
        }
    }
    out
}

//! `razor_usings`: the namespaces a Razor file's `@using` lines bring in.

use resolve_base_model::context::ResolutionContext;
use regex::Regex;
use std::sync::LazyLock;

/// A `@using` (or `@using static`) line: group 1 the namespace (fork index.ts:3914, multiline).
static USING: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"(?m)^\s*@using\s+(?:static\s+)?([A-Za-z_][A-Za-z0-9_.]*)"));

/// The namespaces in scope for a `.razor` file (fork `getRazorUsings`, index.ts:3909-3927): its own `@using` lines,
/// then those of every `_Imports.razor` from its folder up to the project root (`""`), in that order, each once.
/// A file that cannot be read adds nothing.
pub(crate) fn razor_usings(file_path: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
    let Ok(using) = USING.as_ref() else {
        return Vec::new();
    };
    let mut usings: Vec<String> = Vec::new();
    let mut add_from = |path: &str| {
        let Some(text) = ctx.read_file(path) else {
            return;
        };
        for found in using.captures_iter(&text).filter_map(|c| c.get(1)) {
            if !usings.iter().any(|u| u == found.as_str()) {
                usings.push(found.as_str().to_owned());
            }
        }
    };
    add_from(file_path);
    let mut dir = file_path.rsplit_once('/').map_or("", |(dir, _)| dir);
    loop {
        if dir.is_empty() {
            add_from("_Imports.razor");
            break;
        }
        add_from(&format!("{dir}/_Imports.razor"));
        dir = dir.rsplit_once('/').map_or("", |(parent, _)| parent);
    }
    usings
}

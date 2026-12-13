//! `read_workspace_globs`: the workspace patterns a project declares.

use resolve_base_model::context::ResolutionContext;
use resolve_base_jsonc::read_jsonc_file;
use resolve_base_jsonc::OrderedJson;

fn strings(list: &OrderedJson) -> Vec<String> {
    list.as_array()
        .unwrap_or_default()
        .iter()
        .filter_map(|w| w.as_str().map(String::from))
        .collect()
}

/// The root package.json's `workspaces` (an array, or Yarn's `{ packages: [...] }`), then the `packages:` list of
/// `pnpm-workspace.yaml`.
pub(super) fn read_workspace_globs(ctx: &dyn ResolutionContext) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(workspaces) = read_jsonc_file(ctx, "package.json")
        .as_ref()
        .and_then(|p| p.get("workspaces"))
    {
        out.extend(strings(workspaces));
        if let Some(packages) = workspaces.get("packages") {
            out.extend(strings(packages));
        }
    }
    if let Some(yaml) = ctx.read_file("pnpm-workspace.yaml") {
        out.extend(parse_pnpm_packages(&yaml));
    }
    out
}

/// A minimal `packages:` extractor for the one shape pnpm uses (`- 'packages/*'`, `- "apps/*"`, `- tools/build`), so
/// no YAML dependency is needed. A non-blank line that is not indented ends the block.
pub(super) fn parse_pnpm_packages(yaml: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut in_packages = false;
    for line in yaml.lines() {
        let trimmed = line.trim();
        if line
            .trim_start()
            .strip_prefix("packages")
            .is_some_and(|rest| rest.trim_start().starts_with(':'))
        {
            in_packages = true;
            continue;
        }
        if !in_packages {
            continue;
        }
        if let Some(item) = line.trim_start().strip_prefix('-') {
            let item = item.trim();
            let item = item.strip_prefix(['\'', '"']).unwrap_or(item);
            let item = item.strip_suffix(['\'', '"']).unwrap_or(item);
            if !item.is_empty() {
                out.push(item.to_string());
                continue;
            }
        }
        if !trimmed.is_empty() && !line.starts_with(char::is_whitespace) {
            in_packages = false;
        }
    }
    out
}

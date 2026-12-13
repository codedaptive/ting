//! `csharp_project_files`: the `.csproj` and `.props` files in one project directory.

use std::sync::Arc;

use resolve_name_memo::FileText;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;

fn is_project_file(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".csproj") || lower.ends_with(".props")
}

/// The `.csproj` and `.props` files directly in `dir` (`None`: the project root), by name, with their text, in name
/// order. This is the fork's own disk listing (`fs.readdirSync` under the project root, `name-matcher.ts:8023-8036`,
/// `8089-8100`): the directory is listed on disk under `ctx.project_root()`, as the graph holds no project files; with
/// no root, or when the listing fails, there are none. Each file's text is read through `memo`; one that cannot be read
/// is skipped.
pub(crate) fn csharp_project_files(
    dir: Option<&str>,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Vec<(String, Arc<FileText>)> {
    let Some(listing) = ctx.project_root().and_then(|root| std::fs::read_dir(root.join(dir.unwrap_or(""))).ok()) else {
        return Vec::new();
    };
    let mut names: Vec<String> = listing
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| is_project_file(name))
        .collect();
    names.sort();
    names
        .into_iter()
        .filter_map(|name| {
            let text = memo.file(ctx, &dir.map_or_else(|| name.clone(), |dir| format!("{dir}/{name}")))?;
            Some((name, text))
        })
        .collect()
}

use std::sync::Arc;

use super::super::file_text::FileText;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;

fn is_project_file(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".csproj") || lower.ends_with(".props")
}

pub(super) fn csharp_project_files(
    dir: Option<&str>,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Vec<(String, Arc<FileText>)> {
    let (Some(source), Some(root)) = (ctx.file_source(), ctx.project_root()) else {
        return Vec::new();
    };
    let Ok(listing) = source.list_directory(&root.join(dir.unwrap_or(""))) else {
        return Vec::new();
    };
    let mut names: Vec<String> =
        listing.entries.into_iter().map(|entry| entry.name).filter(|name| is_project_file(name)).collect();
    names.sort();
    names
        .into_iter()
        .filter_map(|name| {
            let text = memo.file(ctx, &dir.map_or_else(|| name.clone(), |dir| format!("{dir}/{name}")))?;
            Some((name, text))
        })
        .collect()
}

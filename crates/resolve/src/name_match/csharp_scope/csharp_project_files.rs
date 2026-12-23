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
    let mut names: Vec<String> = if let Some(source) = ctx.file_source() {
        let Some(root) = ctx.project_root() else {
            return Vec::new();
        };
        let Ok(listing) = source.list_directory(&root.join(dir.unwrap_or(""))) else {
            return Vec::new();
        };
        listing.entries.into_iter().map(|entry| entry.name).filter(|name| is_project_file(name)).collect()
    } else {
        let Some(listing) = ctx.project_root().and_then(|root| std::fs::read_dir(root.join(dir.unwrap_or(""))).ok()) else {
            return Vec::new();
        };
        listing
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .filter(|name| is_project_file(name))
            .collect()
    };
    names.sort();
    names
        .into_iter()
        .filter_map(|name| {
            let text = memo.file(ctx, &dir.map_or_else(|| name.clone(), |dir| format!("{dir}/{name}")))?;
            Some((name, text))
        })
        .collect()
}

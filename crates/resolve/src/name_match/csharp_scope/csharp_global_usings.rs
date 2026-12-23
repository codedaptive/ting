use super::csharp_global_usings_in;
use super::remember::remember;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;
use std::collections::HashSet;
use std::sync::Arc;

pub(super) fn csharp_global_usings(
    dir: Option<&str>,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Arc<HashSet<String>> {
    remember(&memo.csharp.global_usings, dir.unwrap_or(".").to_owned(), || {
        let prefix = dir.map_or_else(String::new, |dir| format!("{dir}/"));
        let mut usings = HashSet::new();
        for file in ctx.get_all_files().iter().filter(|f| f.ends_with(".cs") && f.starts_with(&prefix)) {
            let Some(text) = memo.file(ctx, file) else {
                continue;
            };
            usings.extend(csharp_global_usings_in(&text.text));
        }
        Arc::new(usings)
    })
}

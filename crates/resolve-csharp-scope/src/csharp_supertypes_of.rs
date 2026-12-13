//! `csharp_supertypes_of`: the simple names a C# type's declarations derive from.

use std::sync::{Arc, LazyLock};

use crate::is_csharp_member_kind::is_csharp_type_kind;
use crate::remember::remember;
use resolve_name_memo::ExactNameMemo;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::ResolutionContext;
use shared_model::Language;
use regex::Regex;

// Fork `name-matcher.ts:7985`: a dotted name, JavaScript's ASCII `\w` written out. A compile error finds no base.
static BASE_NAME: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| Regex::new(r"[A-Za-z_][A-Za-z0-9_.]*"));

/// `head` cut at its first `{`, with what stands inside `<…>` and `(…)` dropped (fork `name-matcher.ts:7974-7983`).
fn flat_head(head: &str) -> String {
    let head = head.split('{').next().unwrap_or_default();
    let mut depth = 0usize;
    let mut flat = String::new();
    for ch in head.chars() {
        match ch {
            '<' | '(' => depth += 1,
            '>' | ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => flat.push(ch),
            _ => {}
        }
    }
    flat
}

/// The last segment of each dotted name after `type_name :` in `flat`, up to a `where` or the end (fork
/// `name-matcher.ts:7984-7985`).
fn base_names(flat: &str, type_name: &str) -> Vec<String> {
    let pattern = format!(r"(?-u:\b){}\s*:\s*(.*?)(?:(?-u:\b)where(?-u:\b)|$)", regex::escape(type_name));
    let (Some(clause), Ok(base_name)) = (cached_regex(&pattern), &*BASE_NAME) else {
        return Vec::new();
    };
    let bases = clause.captures(flat).and_then(|c| c.get(1)).map_or("", |m| m.as_str());
    base_name
        .find_iter(bases)
        .filter_map(|m| m.as_str().rsplit('.').next())
        .map(str::to_owned)
        .collect()
}

/// Fork `csharpSupertypesOf` (`name-matcher.ts:7964-7987`): the base names of every C# type declaration named
/// `type_name` (every `partial` part), each read from the nine lines from its start, joined by spaces. Files are read
/// through `memo`; the answer is kept there per name.
pub(crate) fn csharp_supertypes_of(
    type_name: &str,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Arc<Vec<String>> {
    remember(&memo.csharp.supers, type_name.to_owned(), || {
        let names = ctx
            .get_nodes_by_name(type_name)
            .into_iter()
            .filter(|decl| decl.language == Language::Csharp && is_csharp_type_kind(decl.kind))
            .flat_map(|decl| {
                let lines = memo.file(ctx, &decl.file_path).map(|f| f.lines.clone()).unwrap_or_default();
                let from = usize::try_from(decl.start_line.saturating_sub(1)).unwrap_or(usize::MAX);
                let head = lines.iter().skip(from).take(9).map(String::as_str).collect::<Vec<_>>().join(" ");
                base_names(&flat_head(&head), type_name)
            })
            .collect();
        Arc::new(names)
    })
}

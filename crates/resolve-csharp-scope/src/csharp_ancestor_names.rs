//! `csharp_ancestor_names`: the simple names of the C# types a type derives from.

use std::collections::HashSet;
use std::sync::{Arc, LazyLock};

use crate::is_csharp_member_kind::is_csharp_type_kind;
use crate::remember::remember;
use crate::split_base_list::split_base_list;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use shared_model::Language;
use shared_model::Node;
use regex::Regex;

// Fork `name-matcher.ts:8298-8300`, JavaScript's ASCII `\b` and `\w` written as such. A compile error finds no base.
static WHERE: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| Regex::new(r"(?-u:\b)where(?-u:\b)"));
static LIST: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| Regex::new(r":\s*([^{;]*)"));
static BASE: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"([A-Za-z_][A-Za-z0-9_]*)\s*(?:<.*)?$"));

fn is_csharp_type(n: &Node) -> bool {
    n.language == Language::Csharp && is_csharp_type_kind(n.kind)
}

/// The base names in `decl`'s header (fork `name-matcher.ts:8296-8301`): its lines from its start, up to seven, until
/// one holds a `{`, joined by spaces; what follows the `:` before the `{` and any `where`, split at top-level commas,
/// each item's last plain name before its type arguments.
fn declared_bases(decl: &Node, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> Vec<String> {
    let (Ok(where_clause), Ok(list), Ok(base)) = (&*WHERE, &*LIST, &*BASE) else {
        return Vec::new();
    };
    let lines = memo.file(ctx, &decl.file_path).map(|f| f.lines.clone()).unwrap_or_default();
    let mut header = String::new();
    let from = usize::try_from(decl.start_line.saturating_sub(1)).unwrap_or(usize::MAX);
    for line in lines.iter().skip(from).take(7) {
        if header.contains('{') {
            break;
        }
        header.push_str(line);
        header.push(' ');
    }
    let head = header.split('{').next().unwrap_or_default();
    let head = where_clause.find(head).map_or(head, |found| &head[..found.start()]);
    let items = list.captures(head).and_then(|c| c.get(1)).map_or("", |m| m.as_str());
    split_base_list(items)
        .iter()
        .filter_map(|item| Some(base.captures(item.trim())?.get(1)?.as_str().to_owned()))
        .collect()
}

/// Fork `csharpAncestorNames` (`name-matcher.ts:8281-8318`): the simple names of the C# types `qn` derives from,
/// through every partial part (every declaration of each qualified name) and every base found by name, level by level
/// until no unseen type is left. Files are read through `memo`; the answer is kept there per qualified name.
pub fn csharp_ancestor_names(
    qn: &str,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Arc<HashSet<String>> {
    remember(&memo.csharp.ancestors, qn.to_owned(), || {
        let mut names = HashSet::new();
        let mut seen = HashSet::from([qn.to_owned()]);
        let mut level = vec![qn.to_owned()];
        while !level.is_empty() {
            let mut bases: Vec<String> = Vec::new();
            for ty in &level {
                for decl in ctx.get_nodes_by_qualified_name(ty).iter().filter(|d| is_csharp_type(d)) {
                    for found in declared_bases(decl, ctx, memo) {
                        if !bases.contains(&found) {
                            bases.push(found);
                        }
                    }
                }
            }
            let mut next = Vec::new();
            for found in bases {
                for t in ctx.get_nodes_by_name(&found).into_iter().filter(is_csharp_type) {
                    if seen.insert(t.qualified_name.clone()) {
                        next.push(t.qualified_name);
                    }
                }
                names.insert(found);
            }
            level = next;
        }
        Arc::new(names)
    })
}

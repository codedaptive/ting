//! `cfml_chain`: a CFML component file and every component file it extends.

use resolve_name_memo::ExactNameMemo;
use crate::cfml_component_files::cfml_component_files;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::ResolutionContext;
use std::collections::HashSet;
use std::collections::VecDeque;

/// Files the walk takes at most (the fork's `chain.size < 30`).
const MAX_FILES: usize = 30;

/// The text before the first `function` or `<cffunction`, case aside, where a component's `extends` is written.
/// A match at the very start, or none, leaves the whole text, as the fork's `text.search(...) >>> 0 || text.length`
/// does.
fn head_of(text: &str) -> &str {
    match cached_regex(r"(?i)\bfunction\b|<cffunction").and_then(|re| re.find(text)) {
        Some(m) if m.start() > 0 => &text[..m.start()],
        _ => text,
    }
}

/// The component path of the first `extends = "path"` in `head`, quotes optional, case aside (the fork's
/// `\bextends\s*=\s*["']?([\w.\/:-]+)["']?`, its `\w` ASCII as JavaScript's is).
fn extends_of(head: &str) -> Option<String> {
    let captures = cached_regex(r#"(?i)\bextends\s*=\s*["']?([A-Za-z0-9_./:-]+)"#)?.captures(head)?;
    Some(captures.get(1)?.as_str().to_owned())
}

/// `file` and the component files it extends, breadth first, through each file's `extends` (fork `cfmlChain`,
/// `name-matcher.ts:8779-8797`): each path is matched to indexed files by `cfml_component_files`, and the walk stops
/// once it holds `MAX_FILES` files. A file that cannot be read extends nothing. Files are read through `memo`, once
/// per resolver; the chain itself is worked out on each call.
pub(crate) fn cfml_chain(file: &str, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> HashSet<String> {
    let mut chain = HashSet::new();
    let mut queue = VecDeque::from([file.to_owned()]);
    while chain.len() < MAX_FILES {
        let Some(next) = queue.pop_front() else {
            break;
        };
        if !chain.insert(next.clone()) {
            continue;
        }
        let text = memo.file(ctx, &next);
        if let Some(path) = extends_of(head_of(text.as_deref().map_or("", |f| f.text.as_str()))) {
            queue.extend(cfml_component_files(&path, &next, ctx));
        }
    }
    chain
}

//! `js_file_assigns_member`: does a JS file give an object a function member of a name itself?

use std::sync::LazyLock;

use regex::Regex;

use resolve_base_model::context::ResolutionContext;

/// `<x>.prototype.<name> = [async] function`, the fork's pattern (name-matcher.ts:25575), its `\w` ASCII as in JS.
static PROTOTYPE_FUNCTION: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"\.prototype\.([0-9A-Za-z_$]+)\s*=\s*(?:async\s+)?function(?-u:\b)").ok());

/// Whether `file`'s text assigns a function to `<x>.prototype.<name>` (fork `jsFileAssignsMember`,
/// name-matcher.ts:25569-25579), as a bundle's closure does where the index holds no node for the member. The one
/// method of the name in another file is then no likelier: rails' `buffer.update(data)` in activestorage.js is the
/// bundled sha256's, not the guides' turbo `History#update`. The fork keeps a per-context memo of each file's names;
/// it changes no answer, so the file is read on each ask.
pub fn js_file_assigns_member(file: &str, name: &str, ctx: &dyn ResolutionContext) -> bool {
    let (Some(pattern), Some(text)) = (PROTOTYPE_FUNCTION.as_ref(), ctx.read_file(file)) else {
        return false;
    };
    pattern
        .captures_iter(&text)
        .any(|c| c.get(1).is_some_and(|m| m.as_str() == name))
}

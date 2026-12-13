//! `ruby_mixins_of`: the superclass and modules a Ruby class or module declaration writes.

use std::sync::Arc;

use crate::ruby_constant_qn::ruby_constant_qn;
use resolve_type_memo::RubyMemo;
use resolve_type_memo::RubyMixins;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::ResolutionContext;
use shared_model::{Node, NodeKind};

/// Fork `name-matcher.ts:8922`: `class Name < (::)?Super` on the declaration's own line.
const SUPERCLASS: &str = r"^\s*class\s+[A-Za-z0-9_:]+\s*<\s*(::)?([A-Z][A-Za-z0-9_:]*)";
/// Fork `8929`, without its trailing look-ahead (`mixin_names` applies it): `include A, B` and its kin.
const MIXIN: &str =
    r"^\s*(include|extend|prepend)\s+([A-Z:][A-Za-z0-9_:]*(?:\s*,\s*[A-Z:][A-Za-z0-9_:]*)*)";
/// One constant of a mixin list.
const CONSTANT: &str = r"[A-Z:][A-Za-z0-9_:]*";

/// What the Ruby class or module `decl` mixes in, read from its own body (a class nested in it has its own mixins) and
/// found by constant lookup from there (fork `rubyMixinsOf`, `name-matcher.ts:8914-8943`): the superclass its
/// declaration line writes, looked up from the enclosing namespace (or the top for `< ::Base`), and every
/// `include`/`extend`/`prepend` line, each constant looked up from `decl` itself (or the top for `::Mod`). A later line's
/// modules go first in their list, since the module mixed in last is asked first; one line's keep their order.
/// Kept in `memo` by node id.
pub(crate) fn ruby_mixins_of(decl: &Node, ctx: &dyn ResolutionContext, memo: &RubyMemo) -> Arc<RubyMixins> {
    if let Some(hit) = memo.mixins.lock().ok().and_then(|m| m.get(&decl.id).cloned()) {
        return hit;
    }
    let found = Arc::new(read_mixins(decl, ctx));
    if let Ok(mut m) = memo.mixins.lock() {
        m.insert(decl.id.clone(), Arc::clone(&found));
    }
    found
}

fn read_mixins(decl: &Node, ctx: &dyn ResolutionContext) -> RubyMixins {
    let q = decl.qualified_name.as_str();
    let mut found = RubyMixins::default();
    let lines = ctx.read_lines(&decl.file_path).unwrap_or_else(|| Arc::from([]));
    let head = (decl.start_line as usize).checked_sub(1).and_then(|i| lines.get(i));
    if let (Some(head), Some(sup)) = (head, cached_regex(SUPERCLASS)) {
        if let Some(c) = sup.captures(head) {
            let scope = if c.get(1).is_some() { "" } else { q.rfind("::").map_or("", |at| &q[..at]) };
            found.superclass = Some(ruby_constant_qn(&c[2], scope, ctx));
        }
    }
    let nested: Vec<(u32, u32)> = ctx
        .get_nodes_in_file(&decl.file_path)
        .iter()
        .filter(|n| matches!(n.kind, NodeKind::Class | NodeKind::Module) && n.id != decl.id)
        .filter(|n| n.start_line > decl.start_line && n.end_line < decl.end_line)
        .map(|n| (n.start_line, n.end_line))
        .collect();
    let end = (decl.end_line as usize).min(lines.len());
    for (i, line) in lines.iter().enumerate().take(end).skip(decl.start_line as usize) {
        let number = i as u32 + 1;
        let Some((keyword, names)) = mixin_names(line) else { continue };
        if nested.iter().any(|&(start, end)| start <= number && end >= number) {
            continue;
        }
        let names = names.into_iter().map(|name| match name.strip_prefix("::") {
            Some(top) => ruby_constant_qn(top, "", ctx),
            None => ruby_constant_qn(name, q, ctx),
        });
        let list = match keyword {
            "include" => &mut found.included,
            "prepend" => &mut found.prepended,
            _ => &mut found.extended,
        };
        list.splice(0..0, names);
    }
    found
}

/// The keyword and constants of a mixin line. The fork's look-ahead `(?![\w:]|\s*[.(])` (`8929`), which Rust's regex
/// lacks, is applied here: the list ends at the last constant that no word character, `:`, `.` or `(` follows, as
/// JavaScript's backtracking finds it (a constant cut short is always followed by a word character), so
/// `include A, B.new` mixes in `A` and `include RouteSet.new` nothing.
fn mixin_names(line: &str) -> Option<(&str, Vec<&str>)> {
    let c = cached_regex(MIXIN)?.captures(line)?;
    let list = c.get(2)?;
    let items: Vec<_> = cached_regex(CONSTANT)?
        .find_iter(list.as_str())
        .map(|m| (m.as_str(), list.start() + m.end()))
        .collect();
    let ends_list = |end: usize| {
        let rest = &line[end..];
        !rest.starts_with(|ch: char| ch.is_ascii_alphanumeric() || ch == '_' || ch == ':')
            && !rest.trim_start().starts_with(['.', '('])
    };
    let kept = items.iter().rposition(|&(_, end)| ends_list(end))?;
    let keyword = c.get(1)?.as_str();
    Some((keyword, items[..=kept].iter().map(|&(name, _)| name).collect()))
}

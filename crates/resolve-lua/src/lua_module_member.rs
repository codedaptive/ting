//! `lua_module_member`: the member of a required Lua module an alias names.

use regex::Regex;

use crate::is_lua_local::is_lua_local;
use crate::lua_alias_expr::lua_alias_expr;
use crate::strip_lua_comments::strip_lua_comments;
use crate::lua_memo::LuaMemo;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use shared_model::NodeKind;

/// How many re-exports a member is followed through before it names nothing (the fork's `depth >= 3`).
const MAX_DEPTH: u8 = 3;

/// The member `path` (`a.b`: `b` of `a`) of the module `require(name)` returns, written in `from_file` (fork
/// `luaModuleMember`, `luaMemberIn` and `luaModuleFile`, name-matcher.ts:2613-2683), with `lua_alias_expr`'s three
/// answers: `Some(None)` when the module is not a project file (`LuaMemo::require_file_node`, the fork's
/// `resolveImport`, which for a Lua require is `resolveLuaRequire`); `None` for the module itself (`path` empty: the
/// module's returned value); else what the module's file holds under the last name: its function or method (the one
/// whose qualified name ends `<owner>::<member>` for an owner, else a method, else the first), what it exports under
/// that name (`return { check = check_phase }`, `_M.check = check_phase`, followed up to three re-exports deep), a
/// `local` alias of its own, its global variable of that name, or nothing. Each answer is kept per file and path; a
/// cycle of re-exports names nothing.
pub(crate) fn lua_module_member(
    name: &str,
    path: &[String],
    from_file: &str,
    ctx: &dyn ResolutionContext,
    memo: &LuaMemo,
    depth: u8,
) -> Option<Option<Node>> {
    let Some(file_node) = memo.require_file_node(name, from_file, ctx) else {
        return Some(None);
    };
    if path.is_empty() {
        return None;
    }
    let key = format!("{}\0{}", file_node.file_path, path.join("."));
    let hit = memo.members.borrow().get(&key).cloned();
    if let Some(hit) = hit {
        return Some(hit);
    }
    memo.members.borrow_mut().insert(key.clone(), None);
    let found = lua_member_in(&file_node.file_path, path, ctx, memo, depth);
    memo.members.borrow_mut().insert(key, found.clone());
    Some(found)
}

/// What `file` holds under the last of `path` (fork `luaMemberIn`).
fn lua_member_in(file: &str, path: &[String], ctx: &dyn ResolutionContext, memo: &LuaMemo, depth: u8) -> Option<Node> {
    let member = path.last()?;
    let nodes = ctx.shared_nodes_in_file(file);
    let in_file: Vec<&Node> = nodes.iter().filter(|n| &n.name == member).collect();
    let fns: Vec<&Node> = in_file.iter().copied().filter(|n| is_callable(n)).collect();
    if let Some(first) = fns.first() {
        let owned = path
            .len()
            .checked_sub(2)
            .and_then(|at| fns.iter().find(|n| n.qualified_name.ends_with(&format!("{}::{member}", path[at]))));
        let pick = owned.or_else(|| fns.iter().find(|n| n.kind == NodeKind::Method)).unwrap_or(first);
        return Some((*pick).clone());
    }
    if depth >= MAX_DEPTH {
        return None;
    }
    if let Some(found) = exported_member(file, member, &nodes, ctx, memo, depth) {
        return found;
    }
    let alias = in_file.iter().find(|n| n.kind == NodeKind::Variable && n.signature.is_some() && is_lua_local(n, ctx));
    if let Some(next) = alias.and_then(|a| {
        lua_alias_expr(a.signature.as_deref().unwrap_or(""), &a.file_path, a.start_line, &a.name, ctx, memo, depth + 1)
    }) {
        return next;
    }
    in_file.iter().find(|n| n.kind == NodeKind::Variable && !is_lua_local(n, ctx)).map(|n| (*n).clone())
}

/// What the module exports under `member` once its comments are stripped: the first `member = <name or a.b>`
/// written at a line start or after whitespace, `{`, `,` or `.`, and ended by `,`, `;`, `}` or the line's end, when
/// it names something else. A plain name is that file's function or method first; else what it names as an alias.
/// `None` when nothing is decided this way.
fn exported_member(
    file: &str,
    member: &str,
    nodes: &[Node],
    ctx: &dyn ResolutionContext,
    memo: &LuaMemo,
    depth: u8,
) -> Option<Option<Node>> {
    let source = strip_lua_comments(&ctx.read_file(file).unwrap_or_default());
    let pattern = format!(
        r"(?m)(?:^|[\s{{,.]){}\s*=\s*([A-Za-z_][0-9A-Za-z_]*(?:\s*\.\s*[A-Za-z_][0-9A-Za-z_]*)*)\s*(?:[,;}}]|$)",
        regex::escape(member)
    );
    let caps = Regex::new(&pattern).ok()?.captures(&source)?;
    let rhs = caps.get(1)?.as_str();
    if rhs == member {
        return None;
    }
    // The fork counts the lines before the match's first character, plus one.
    let line = u32::try_from(source[..caps.get(0)?.start()].split('\n').count() + 1).unwrap_or(u32::MAX);
    if !rhs.contains('.') {
        if let Some(found) = nodes.iter().find(|n| n.name == rhs && is_callable(n)) {
            return Some(Some(found.clone()));
        }
    }
    lua_alias_expr(rhs, file, line, member, ctx, memo, depth + 1)
}

fn is_callable(n: &Node) -> bool {
    matches!(n.kind, NodeKind::Function | NodeKind::Method)
}

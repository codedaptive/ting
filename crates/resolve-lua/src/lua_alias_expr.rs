//! `lua_alias_expr`: what a Lua alias's right-hand side names.

use std::sync::LazyLock;

use regex::Regex;

use crate::lua_global_functions::LUA_GLOBAL_FUNCTIONS;
use crate::lua_library_tables::LUA_LIBRARY_TABLES;
use crate::lua_local_decl::lua_local_decl;
use crate::lua_module_member::lua_module_member;
use crate::lua_memo::LuaMemo;
use resolve_receiver_words::shares_receiver_word;
use resolve_base_model::context::ResolutionContext;
use shared_files::is_test_path;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

/// `require "m"`, or a loader named for it (kong's `reload_module("spec.internal.misc")`), then any `.member`s (fork
/// `LUA_REQUIRE_ALIAS`, name-matcher.ts:2510). The fork's quote backreference is written as two alternatives, and its
/// `\w` is ASCII.
static REQUIRE_ALIAS: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r#"^(?:require|[A-Za-z_][0-9A-Za-z_]*(?:[Rr]equire|_module|[Ii]mport))\s*\(?\s*(?:"([^"']+)"|'([^"']+)')\s*\)?((?:\s*\.\s*[A-Za-z_][0-9A-Za-z_]*)*)\s*$"#,
    )
    .ok()
});

/// A name and any `.member`s (fork `LUA_NAME_ALIAS`, name-matcher.ts:2511).
static NAME_ALIAS: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^([A-Za-z_][0-9A-Za-z_]*)((?:\s*\.\s*[A-Za-z_][0-9A-Za-z_]*)*)\s*$").ok());

/// What the alias `name`, written `written` (a signature `= …`, or a bare right-hand side) on `line` of `file`, names
/// (fork `luaAliasOf` and `luaAliasExpr`, name-matcher.ts:2564-2611). Three answers: `Some(Some(node))`, a project
/// function (or a module's own global); `Some(None)`, no edge (the standard library, an outside module); `None`, not
/// an alias, so the reference resolves as any other.
///
/// A `require` names the module's member (`lua_module_member`). A name through a `local` that requires a module
/// names that module's member; through any other `local`, nothing decided. A bare global function is the standard
/// library's; a member of a host table (kong's `kong.response.clear_header`) is the one Lua method of a table named
/// after its holder, a test's only for a test; a library table's function is the one the project patches into it
/// (kong's `ngx.sleep`; a test's stand-in only for that test), else the library's. `depth` counts re-exports followed.
pub(crate) fn lua_alias_expr(
    written: &str,
    file: &str,
    line: u32,
    name: &str,
    ctx: &dyn ResolutionContext,
    memo: &LuaMemo,
    depth: u8,
) -> Option<Option<Node>> {
    let rhs = alias_rhs(written);
    if let Some((module, members)) = require_parts(rhs) {
        return lua_module_member(&module, &members, file, ctx, memo, depth);
    }
    let caps = NAME_ALIAS.as_ref()?.captures(rhs)?;
    let root = caps.get(1).map_or("", |m| m.as_str());
    let path = lua_members(caps.get(2).map_or("", |m| m.as_str()));
    let root_decl = if root == name { None } else { lua_local_decl(root, file, line.saturating_sub(1), ctx) };
    if let Some(decl) = root_decl {
        let (module, mut members) = require_parts(alias_rhs(decl.signature.as_deref().unwrap_or("")))
            .filter(|_| !path.is_empty())?;
        members.extend(path);
        return lua_module_member(&module, &members, &decl.file_path, ctx, memo, depth);
    }
    if path.is_empty() {
        return LUA_GLOBAL_FUNCTIONS.contains(&root).then_some(None);
    }
    if !LUA_LIBRARY_TABLES.contains(&root) {
        return host_table_member(root, &path, file, ctx).map(Some);
    }
    if path.len() != 1 {
        return None;
    }
    Some(patched_library_function(root, &path[0], file, ctx))
}

/// `written` without a leading `=`, trimmed (the fork's `signature.replace(/^\s*=\s*/, '').trim()`).
fn alias_rhs(written: &str) -> &str {
    let trimmed = written.trim_start();
    trimmed.strip_prefix('=').unwrap_or(trimmed).trim()
}

/// The module and `.member`s of a `require` alias.
fn require_parts(rhs: &str) -> Option<(String, Vec<String>)> {
    let caps = REQUIRE_ALIAS.as_ref()?.captures(rhs)?;
    let module = caps.get(1).or_else(|| caps.get(2))?.as_str().to_string();
    Some((module, lua_members(caps.get(3).map_or("", |m| m.as_str()))))
}

/// The members of a `.a . b` chain (the fork's `luaMembers`).
fn lua_members(chain: &str) -> Vec<String> {
    chain.split('.').map(str::trim).filter(|s| !s.is_empty()).map(String::from).collect()
}

/// The one Lua method named for the last of `path` whose owner shares a word with its holder (the member before it,
/// or `root`); a test file's only for an alias in a test file.
fn host_table_member(root: &str, path: &[String], site: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    let member = path.last()?;
    let holder = if path.len() > 1 { path[path.len() - 2].as_str() } else { root };
    let nodes = ctx.shared_nodes_by_name(member);
    let owned: Vec<&Node> = nodes
        .iter()
        .filter(|n| {
            matches!(n.language, Language::Lua | Language::Luau)
                && n.kind == NodeKind::Method
                && shares_receiver_word(holder, n)
                && !(is_test_path(&n.file_path) && !is_test_path(site))
        })
        .collect();
    match owned.as_slice() {
        [one] => Some((*one).clone()),
        _ => None,
    }
}

/// The one function or method `member` declared under the library table `root` (its qualified name's first
/// segment, up to `::` or `.`), in `site` or outside the tests.
fn patched_library_function(root: &str, member: &str, site: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    let nodes = ctx.shared_nodes_by_name(member);
    let patched: Vec<&Node> = nodes
        .iter()
        .filter(|n| {
            matches!(n.kind, NodeKind::Function | NodeKind::Method)
                && n.qualified_name.split("::").next().and_then(|head| head.split('.').next()) == Some(root)
                && (n.file_path == site || !is_test_path(&n.file_path))
        })
        .collect();
    match patched.as_slice() {
        [one] => Some((*one).clone()),
        _ => None,
    }
}

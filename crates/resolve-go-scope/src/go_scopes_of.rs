//! `go_scopes_of`: where each declaration of a Go name binds it.

use std::rc::Rc;
use std::sync::LazyLock;

use regex::Regex;

use crate::go_block_at::go_block_at;
use crate::go_header_blocks::go_header_blocks;
use crate::go_statement_end::go_statement_end;
use resolve_go_declarations::{GoDecl, GoDeclKind};
use crate::go_scope_index::GoScopeIndex;

/// A line opening the next `case` or `default:` clause (fork line 3704).
static CLAUSE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"\n[ \t]*(?:case(?:[^A-Za-z0-9_]|$)|default[ \t]*:)").ok());

/// Every `(start, end, declaration)` range binding `name` in `index`, read once per name (fork `goScopesOf`,
/// `src/resolution/name-matcher.ts:3684-3714`). A parameter binds in its function's body; a header's name in its
/// statement's blocks; any other name from its statement's end to its block's end, or to the next `case` clause of
/// that block. A name declared outside every block is package-level and binds nothing here.
pub(crate) fn go_scopes_of(index: &GoScopeIndex, name: &str) -> Rc<Vec<(usize, usize, GoDecl)>> {
    if let Some(hit) = index.scopes.borrow().get(name) {
        return Rc::clone(hit);
    }
    let mut scopes = Vec::new();
    for d in index.decls.get(name).into_iter().flatten() {
        if let (GoDeclKind::Param, Some(body)) = (d.kind, d.body) {
            scopes.push((body, index.close.get(&body).copied().unwrap_or(index.code.len()), d.clone()));
            continue;
        }
        let Some(block) = go_block_at(index, d.at) else { continue };
        if d.kind == GoDeclKind::Header {
            scopes.extend(go_header_blocks(index, d.at).into_iter().map(|(start, end)| (start, end, d.clone())));
            continue;
        }
        let from = go_statement_end(&index.code, d.at);
        let to = clause_end(index, from, block);
        if from < to {
            scopes.push((from, to, d.clone()));
        }
    }
    let scopes = Rc::new(scopes);
    index.scopes.borrow_mut().insert(name.to_string(), Rc::clone(&scopes));
    scopes
}

/// The end of `block` as seen from `from`: the first `case` / `default:` line after `from` that opens a clause of
/// `block` itself, else the block's `}`.
fn clause_end(index: &GoScopeIndex, from: usize, block: (usize, usize)) -> usize {
    let Some(clause) = CLAUSE.as_ref() else { return block.1 };
    let mut search = from;
    while let Some(m) = clause.find_at(&index.code, search) {
        if m.start() >= block.1 {
            break;
        }
        if go_block_at(index, m.start() + 1).map(|(open, _)| open) == Some(block.0) {
            return m.start();
        }
        search = m.start() + 1;
    }
    block.1
}

//! `go_asserted_local_type`: the type a Go local is asserted to where it is declared.

use std::sync::LazyLock;

use regex::Regex;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

use resolve_go_declarations::GoDeclKind;
use resolve_go_syntax::{GoChainLinkKind, go_chain_links};
use resolve_go_qualifiers::go_ref_local_decl;
use resolve_go_memo::GoMemo;
use resolve_go_specs::go_assertion_bindings;

/// The names and `:=` or `=` of the declaration, from its first name; the fork's `(?!=)` is checked after the match
/// (fork line 26154).
static HEAD: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*[ \t]*(?:,[ \t]*[A-Za-z_][A-Za-z0-9_]*[ \t]*)?:?=").ok()
});

/// The type, as written, that the Go local `name` in scope at `r` is asserted to where it is declared: `T` of
/// `v, ok := x.(T)` in an `if` header, `*Wrapper` of `wr := v.(*Wrapper)`, `storage.Store` of
/// `var st, _ = v.(storage.Store)` (fork `goAssertedLocalType`, `src/resolution/name-matcher.ts:26135-26172`). The
/// scope reader says which declaration that is, so an `if` header's binding does not reach a later variable of the
/// name, one in a block that has ended does not hide it, and a comment declares nothing. The asserted value goes to
/// the first name only, and the assertion must be the whole value. `None` when the name in scope is declared some
/// other way: a parameter, a type switch's variable, a value that only starts with an assertion (`x.(T).field`).
pub fn go_asserted_local_type(
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> Option<String> {
    if !go_assertion_bindings(&r.file_path, ctx, go).contains(name) {
        return None;
    }
    let decl = go_ref_local_decl(name, r, ctx, go).filter(|d| d.kind != GoDeclKind::Param)?;
    let index = go.scopes.index(ctx, &r.file_path)?;
    let code = index.code.as_str();
    let before = code.get(..decl.at)?;
    let line_start = before.rfind('\n').map_or(0, |nl| nl + 1);
    if before[line_start..].trim_end_matches([' ', '\t']).ends_with(',') {
        return None;
    }
    let head = HEAD.as_ref()?.find(code.get(decl.at..)?)?;
    let after = decl.at + head.end();
    if code.as_bytes().get(after) == Some(&b'=') {
        return None;
    }
    let value = after + code[after..].bytes().take_while(|&c| c == b' ' || c == b'\t').count();
    let (links, end) = go_chain_links(code, value, false);
    let last = links.last()?;
    // The assertion is the whole value: nothing follows it, not even another value (`a, b := x.(T), y`).
    let whole = matches!(code.as_bytes().get(end), None | Some(b';' | b'\r' | b'\n'));
    let asserted = links.len() >= 2 && last.kind == GoChainLinkKind::Assert && last.text != "type";
    (asserted && whole).then(|| last.text.clone())
}

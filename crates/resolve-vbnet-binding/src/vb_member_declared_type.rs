//! `vb_member_declared_type`: the type a VB.NET field or property declares itself with.

use std::sync::LazyLock;

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use regex::Regex;

use crate::vb_code_window::vb_code_window;
use resolve_vbnet_types::{VbBinding, VbType, read_vb_type, vb_binding_on, vb_close_paren, vb_value_binding};

/// A property's `As` clause, group 1 its `New`.
static AS_CLAUSE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?i)^\s*As\s+(New\s+)?").ok());

/// The type a field or property declares itself with, read from its first three code lines joined (fork
/// `memberDeclaredType`, vbnet-receivers.ts:990-1012): a property's `As` type after its name and any parameter list
/// (never an array after `As New`; `None` when the parameter list does not close or no `As` follows); else the type
/// `vb_binding_on` reads for the member's name; else the type its initializer creates or casts to (`Private x = New
/// Foo()`).
pub fn vb_member_declared_type(member: &Node, ctx: &dyn ResolutionContext) -> Option<VbType> {
    let start = member.start_line.saturating_sub(1) as usize;
    let code = vb_code_window(&member.file_path, start, start + 3, ctx);
    let name = regex::escape(&member.name);
    let property = Regex::new(&format!(r"(?i)\bProperty\s+{name}\b\s*")).ok()?;
    if let Some(m) = property.find(&code) {
        return property_type(&code, m.end());
    }
    if let Some(VbBinding::Type(t)) = vb_binding_on(&code, &member.name) {
        return Some(t);
    }
    match vb_value_binding(&code[initializer(&code, &name)?..]) {
        VbBinding::Type(t) => Some(t),
        _ => None,
    }
}

/// The `As` type of a property whose name ends at byte `at`, past its parameter list.
fn property_type(code: &str, mut at: usize) -> Option<VbType> {
    if code[at..].starts_with('(') {
        at = vb_close_paren(code, at)? + 1;
    }
    let c = AS_CLAUSE.as_ref()?.captures(&code[at..])?;
    let t = read_vb_type(code, at + c.get(0)?.end())?;
    Some(match c.get(1) {
        Some(_) => VbType { array: false, ..t },
        None => t,
    })
}

/// The byte after the `=` of the first `name =` not right after a word character or `.` and not an `==` (the fork's
/// `(?<![\w.])name\s*=(?!=)`).
fn initializer(code: &str, name: &str) -> Option<usize> {
    let re = Regex::new(&format!(r"(?i){name}\s*=")).ok()?;
    let mut from = 0;
    while let Some(m) = re.find_at(code, from) {
        let before = code[..m.start()].chars().next_back();
        let after_word = before.is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '.');
        if !after_word && !code[m.end()..].starts_with('=') {
            return Some(m.end());
        }
        from = m.start() + code[m.start()..].chars().next().map_or(1, char::len_utf8);
    }
    None
}

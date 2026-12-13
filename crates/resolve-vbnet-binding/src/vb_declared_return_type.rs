//! `vb_declared_return_type`: the type a VB.NET method or property returns, as declared.

use std::sync::LazyLock;

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use regex::Regex;

use crate::vb_code_window::vb_code_window;
use resolve_vbnet_types::{VbType, read_vb_type, vb_close_paren};

/// A `(` after optional whitespace: a type parameter or parameter list opens.
static OPEN: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\s*\(").ok());
/// The `As` before a return type.
static AS: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?i)^\s*As\s+").ok());

/// The type a method, function or property returns, read from its first seven code lines joined (fork
/// `declaredReturnType`, vbnet-receivers.ts:1053-1069): the `As` type after its `Function` or `Property` head and up
/// to two parenthesized lists (`(Of T)`, then the parameters). `None` for a `Sub`, when no head names it, when a list
/// does not close, or when no `As` follows.
pub fn vb_declared_return_type(n: &Node, ctx: &dyn ResolutionContext) -> Option<VbType> {
    let start = n.start_line.saturating_sub(1) as usize;
    let code = vb_code_window(&n.file_path, start, start + 7, ctx);
    let head = Regex::new(&format!(r"(?i)\b(Function|Property|Sub)\s+{}\b", regex::escape(&n.name))).ok()?;
    let c = head.captures(&code)?;
    if c.get(1)?.as_str().eq_ignore_ascii_case("sub") {
        return None;
    }
    let mut at = c.get(0)?.end();
    for _ in 0..2 {
        let Some(open) = OPEN.as_ref()?.find(&code[at..]) else {
            break;
        };
        at = vb_close_paren(&code, at + open.end() - 1)? + 1;
    }
    let m = AS.as_ref()?.find(&code[at..])?;
    read_vb_type(&code, at + m.end())
}

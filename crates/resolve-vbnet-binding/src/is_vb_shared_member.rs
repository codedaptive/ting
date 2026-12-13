//! `is_vb_shared_member`: whether a VB.NET member belongs to its type rather than to an instance.

use std::sync::LazyLock;

use resolve_base_model::context::ResolutionContext;
use shared_model::{Node, NodeKind};
use regex::Regex;

use crate::vb_code_window::vb_code_window;

/// `Const` and the whitespace after it.
static CONST: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?i)\bConst\s+").ok());

/// Members that belong to a type without saying `Shared`: a constant, an `Enum` case, a nested type (fork
/// `VB_SHARED_READ_KINDS`, vbnet-receivers.ts:1423-1424, with `VB_TYPE_LIKE_KINDS` at :742).
const VB_SHARED_READ_KINDS: [NodeKind; 7] = [
    NodeKind::Constant,
    NodeKind::EnumMember,
    NodeKind::Class,
    NodeKind::Struct,
    NodeKind::Interface,
    NodeKind::Enum,
    NodeKind::TypeAlias,
];

/// Whether a member belongs to its type rather than to an instance (fork `isSharedMember`, vbnet-receivers.ts:
/// 1423-1436): it is static, one of the shared-read kinds, or a field whose first three code lines joined declare its
/// name after `Const`, directly or after a `,` with no `=` between (`Const A, B As Integer`); the name may not run on
/// into more of a name or a type character.
pub fn is_vb_shared_member(n: &Node, ctx: &dyn ResolutionContext) -> bool {
    if n.is_static == Some(true) || VB_SHARED_READ_KINDS.contains(&n.kind) {
        return true;
    }
    if n.kind != NodeKind::Field {
        return false;
    }
    let start = n.start_line.saturating_sub(1) as usize;
    let code = vb_code_window(&n.file_path, start, start + 3, ctx);
    let (Some(konst), Ok(name)) = (CONST.as_ref(), Regex::new(&format!(r"(?i)^{}", regex::escape(&n.name)))) else {
        return false;
    };
    konst.find_iter(&code).any(|m| {
        let rest = &code[m.end()..];
        let declarators = &rest[..rest.find('=').unwrap_or(rest.len())];
        let after_commas = declarators.match_indices(',').map(|(i, _)| {
            let after = &rest[i + 1..];
            i + 1 + after.len() - after.trim_start().len()
        });
        std::iter::once(0).chain(after_commas).any(|at| declares(&rest[at..], &name))
    })
}

/// Whether `text` starts with the name and no more of a name or a type character follows it (the fork's
/// `(?![\w$%&!#@])`).
fn declares(text: &str, name: &Regex) -> bool {
    name.find(text).is_some_and(|m| {
        !text[m.end()..].starts_with(|ch: char| ch.is_ascii_alphanumeric() || "_$%&!#@".contains(ch))
    })
}

//! `is_define_constant`: whether a node is a C/C++ `#define`.

use shared_model::Node;
use shared_model::NodeKind;

/// Whether `n` is a `constant` whose signature is a `#define` (fork `CPP_DEFINE_SIGNATURE`, `/^\s*#\s*define\b/`,
/// `types.ts:596`): the extraction mints one for each function-like macro. A macro is a value, never a callee, and a
/// namesake of it makes a C/C++ `NAME(x)` an expansion.
pub fn is_define_constant(n: &Node) -> bool {
    if n.kind != NodeKind::Constant {
        return false;
    }
    let Some(directive) = n.signature.as_deref().and_then(|s| s.trim_start().strip_prefix('#')) else {
        return false;
    };
    directive
        .trim_start()
        .strip_prefix("define")
        .is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
}

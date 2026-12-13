//! `vb_type_key`: the key two VB.NET types are compared by.

use crate::vb_builtin_keyword::vb_builtin_keyword;
use crate::vb_type::VbType;

/// A type's key for comparing two of them: the built-in keyword or the lowercased name, `[]` after it for an array
/// (fork `typeKey`, vbnet-receivers.ts:104-108).
pub fn vb_type_key(t: &VbType) -> String {
    let lower = t.name.to_lowercase();
    let base = vb_builtin_keyword(&lower).unwrap_or(&lower);
    format!("{base}{}", if t.array { "[]" } else { "" })
}

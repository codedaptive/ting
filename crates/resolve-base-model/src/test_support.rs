//! Source positions, declarations and references for resolver fixtures.

use ::shared_model::Language;
use ::shared_model::ReferenceKind;
use super::types::UnresolvedRef;
pub mod declared;
pub mod source_ref;
pub use declared::declared;
pub use source_ref::source_ref;

/// A reference at line `line`, column 10.
pub fn uref(
    from: &str,
    name: &str,
    kind: ReferenceKind,
    file_path: &str,
    language: Language,
    line: u32,
) -> UnresolvedRef {
    UnresolvedRef {
        from_node_id: from.into(),
        reference_name: name.into(),
        reference_kind: kind,
        line,
        column: 10,
        file_path: file_path.into(),
        language,
        candidates: None,
        row_id: None,
        name_tail: None,
    }
}

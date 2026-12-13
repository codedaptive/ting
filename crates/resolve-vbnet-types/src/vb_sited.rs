//! `vb_sited`: a VB.NET type with where it is written.

use crate::vb_type::VbType;

/// `t`, and the type arguments written inside it, written at `file:line` (fork `sited`, vbnet-receivers.ts:171-174).
pub fn vb_sited(t: Option<VbType>, file: &str, line: u32) -> Option<VbType> {
    t.map(|t| VbType {
        file: Some(file.to_string()),
        line: Some(line),
        args: t
            .args
            .map(|args| args.into_iter().filter_map(|a| vb_sited(Some(a), file, line)).collect()),
        ..t
    })
}

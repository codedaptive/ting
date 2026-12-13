//! `vb_substitute`: a type parameter replaced by its argument.

use std::collections::HashMap;

use crate::vb_type::VbType;

/// `t` with a type parameter replaced by what `args` (keyed by lowercased parameter name) says it stands for: a type
/// with no qualifier, not an array, whose lowercased name `args` has; else `t` (fork `substitute`,
/// vbnet-receivers.ts:562-565).
pub fn vb_substitute(t: &VbType, args: &HashMap<String, VbType>) -> VbType {
    let bound = (t.qualifier.is_none() && !t.array)
        .then(|| args.get(&t.name.to_lowercase()))
        .flatten();
    bound.unwrap_or(t).clone()
}

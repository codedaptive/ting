//! `member_of`: a name a C++ class declares, itself or through its bases.

use std::collections::HashSet;

use crate::cpp_declared::CppDeclared;
use crate::cpp_lookup::CppLookup;
use crate::declared_in::declared_in;
use shared_model::Node;

/// How many base classes deep a member is looked for (fork `MAX_BASE_DEPTH`, cpp-type-aliases.ts:38).
const MAX_BASE_DEPTH: usize = 4;

fn inherited(
    cls: &str,
    name: &str,
    named: &[Node],
    lookup: &CppLookup,
    depth: usize,
    seen: &mut HashSet<String>,
) -> Option<CppDeclared> {
    let own = declared_in(cls, name, named);
    if own.is_some() || depth >= MAX_BASE_DEPTH {
        return own;
    }
    seen.insert(cls.to_owned());
    for base in lookup.bases.bases(cls, lookup.ctx).iter() {
        if seen.contains(base) {
            continue;
        }
        if let Some(found) = inherited(base, name, named, lookup, depth + 1, seen) {
            return Some(found);
        }
    }
    None
}

/// What the scope `cls` declares as `name` among `named`, else what its bases do, depth first in the order its base
/// clauses write them, at most `MAX_BASE_DEPTH` bases deep and each class once (fork `memberOf`,
/// cpp-type-aliases.ts:578-597). A namespace has no bases, so for one this is `declared_in`.
pub(crate) fn member_of(
    cls: &str,
    name: &str,
    named: &[Node],
    lookup: &CppLookup,
) -> Option<CppDeclared> {
    inherited(cls, name, named, lookup, 0, &mut HashSet::new())
}

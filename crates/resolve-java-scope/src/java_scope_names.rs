//! `java_scope_names`: the type names a bare Java call can reach a method of, through the types around it.

use std::collections::HashSet;
use std::collections::VecDeque;

/// The fork stops its walk once it has seen this many names (`name-matcher.ts:5011`), bounding the work for deep or
/// cyclic hierarchies; a method owned further up is out of scope.
const MAX_NAMES: usize = 40;

/// The first `MAX_NAMES` distinct names a breadth-first walk from `around` reaches through `supertypes_of`, in the
/// fork's order (`isJavaMethodInScope`, `name-matcher.ts:5009-5017`). The fork tests each name against the method's
/// owner as it is dequeued; collecting the same names first and testing membership gives the same answer, and lets
/// one walk serve every candidate of a reference.
pub(crate) fn java_scope_names(
    around: Vec<String>,
    mut supertypes_of: impl FnMut(&str) -> Vec<String>,
) -> HashSet<String> {
    let mut seen = HashSet::new();
    let mut queue = VecDeque::from(around);
    while seen.len() < MAX_NAMES {
        let Some(name) = queue.pop_front() else { break };
        if seen.contains(&name) {
            continue;
        }
        queue.extend(supertypes_of(&name));
        seen.insert(name);
    }
    seen
}

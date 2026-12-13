//! `definition_delta`: the names whose definition set a sync changed.

use std::collections::BTreeSet;

/// The sorted, distinct names of the pairs in exactly one of `before` and `after`: a (file, name) pair present
/// before but not after was removed or renamed away, one present after but not before was added (fork `4fdda779`,
/// `src/extraction/index.ts`:4091-4109). A pair on both sides only moved its node id, which reattachment follows,
/// so a body-only edit gives no names. Compared per file, not as one name set: a name added in one file while
/// another touched file already defined it still changes which definitions a reference can bind to.
pub fn definition_delta(before: &BTreeSet<(String, String)>, after: &BTreeSet<(String, String)>) -> Vec<String> {
    let names: BTreeSet<&str> = before.symmetric_difference(after).map(|(_, name)| name.as_str()).collect();
    names.into_iter().map(str::to_string).collect()
}

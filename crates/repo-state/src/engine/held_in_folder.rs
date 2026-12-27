use std::ops::Deref;
use std::path::Path;

use super::held_verdict_in_working_copy;
use super::sparse_context::sparse_context;
use super::HeldVerdict;
use crate::Vcs;

pub fn held_in_folder<'a, V, D>(vcs: D, root: &Path) -> impl Fn(&str) -> HeldVerdict + 'a
where
    V: Vcs + ?Sized + 'a,
    D: Deref<Target = V> + 'a,
{
    let (top, prefix) = sparse_context(&*vcs, root);
    let held = held_verdict_in_working_copy(vcs, &top);
    move |path| {
        if prefix.is_empty() {
            held(path)
        } else {
            held(&format!("{prefix}{path}"))
        }
    }
}

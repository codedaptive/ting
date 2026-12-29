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
    let context = sparse_context(&*vcs, root)
        .map(|(top, prefix)| (held_verdict_in_working_copy(vcs, &top), prefix));
    move |path| match &context {
        None => HeldVerdict::Unknown,
        Some((held, prefix)) if prefix.is_empty() => held(path),
        Some((held, prefix)) => held(&format!("{prefix}{path}")),
    }
}

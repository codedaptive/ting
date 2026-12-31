use std::path::Path;

use super::{held_verdict_in_working_copy, HeldVerdict};
use crate::Vcs;

pub fn held_in_working_copy<'a, V: Vcs + ?Sized>(vcs: &'a V, root: &Path) -> impl Fn(&str) -> bool + 'a {
    let verdict = held_verdict_in_working_copy(vcs, root);
    move |path| verdict(path) == HeldVerdict::Held
}

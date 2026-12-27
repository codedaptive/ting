use std::collections::HashSet;
use std::ops::Deref;
use std::path::Path;

use super::git_holds::git_holds;
use super::jj_sparse_prefixes::jj_sparse_prefixes;
use super::prefixes_hold::prefixes_hold;
use super::tracked_left_out::tracked_left_out;
use super::HeldVerdict::{self, Held, NotHeld};
use crate::{OwnRepository, Vcs};

pub(super) fn held_verdict_in_working_copy<'a, V, D>(
    vcs: D,
    root: &Path,
) -> impl Fn(&str) -> HeldVerdict + 'a
where
    V: Vcs + ?Sized + 'a,
    D: Deref<Target = V> + 'a,
{
    let prefixes = std::fs::read(root.join(".jj/working_copy/tree_state"))
        .ok()
        .and_then(|bytes| jj_sparse_prefixes(&bytes));
    let sparse = match &prefixes {
        Some(_) => Ok(false),
        None => match Vcs::own_repository(&*vcs, root) {
            Ok(OwnRepository::Embedded | OwnRepository::OtherWorkingCopy) => {
                Vcs::is_sparse(&*vcs, root)
            }
            _ => Ok(false),
        },
    };
    let left_out = match sparse {
        Ok(true) => tracked_left_out(&*vcs, root),
        _ => HashSet::new(),
    };
    let git = git_holds(root.to_owned(), sparse, left_out, move |root, asked| {
        vcs.sparse_leaves_out(root, asked)
    });
    move |path| match &prefixes {
        Some(prefixes) if prefixes_hold(prefixes, path) => Held,
        Some(_) => NotHeld,
        None => git(path),
    }
}

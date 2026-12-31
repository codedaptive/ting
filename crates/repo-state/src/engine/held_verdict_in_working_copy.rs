use std::collections::HashSet;
use std::ops::Deref;
use std::path::Path;

use super::git_holds::git_holds;
use super::jj_working_copy_prefixes::jj_working_copy_prefixes;
use super::prefixes_hold::prefixes_hold;
use super::tracked_left_out::tracked_left_out;
use super::HeldVerdict::{self, Held, NotHeld, Unknown};
use crate::{OwnRepository, Vcs};

pub(super) fn held_verdict_in_working_copy<'a, V, D>(
    vcs: D,
    root: &Path,
) -> impl Fn(&str) -> HeldVerdict + 'a
where
    V: Vcs + ?Sized + 'a,
    D: Deref<Target = V> + 'a,
{
    let prefixes = jj_working_copy_prefixes(root);
    let sparse = match &prefixes {
        Some(_) => Ok(false),
        None => match Vcs::own_repository(&*vcs, root) {
            Ok(OwnRepository::Embedded | OwnRepository::OtherWorkingCopy) => {
                crate::sparse_checkout_on(&*vcs, root)
            }
            Ok(OwnRepository::None) | Err(crate::VcsError::NotAWorkingCopy) => Ok(false),
            Err(error) => Err(error),
        },
    };
    let git = match sparse {
        Ok(true) => tracked_left_out(&*vcs, root),
        _ => Some(HashSet::new()),
    }
    .map(|left_out| {
        git_holds(root.to_owned(), sparse, left_out, move |root, asked| {
            vcs.sparse_leaves_out(root, asked)
        })
    });
    move |path| match &prefixes {
        Some(prefixes) if prefixes_hold(prefixes, path) => Held,
        Some(_) => NotHeld,
        None => git.as_ref().map_or(Unknown, |git| git(path)),
    }
}

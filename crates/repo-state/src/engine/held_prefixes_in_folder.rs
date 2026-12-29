use std::ops::Deref;
use std::path::Path;

use super::cone_prefixes::cone_prefixes;
use super::jj_working_copy_prefixes::jj_working_copy_prefixes;
use super::sparse_context::sparse_context;
use crate::{OwnRepository, Vcs};

pub(crate) fn held_prefixes_in_folder<'a, V, D>(
    vcs: D,
    root: &Path,
) -> impl Fn(&str) -> Option<Vec<String>> + 'a
where
    V: Vcs + ?Sized + 'a,
    D: Deref<Target = V> + 'a,
{
    let context = sparse_context(&*vcs, root).and_then(|(top, prefix)| {
        let prefixes = jj_working_copy_prefixes(&top).or_else(|| {
            if !matches!(
                Vcs::own_repository(&*vcs, &top),
                Ok(OwnRepository::Embedded | OwnRepository::OtherWorkingCopy)
            ) {
                return None;
            }
            let sparse = Vcs::sparse_patterns(&*vcs, &top).ok().filter(|sparse| sparse.cone)?;
            crate::sparse_checkout_on(&*vcs, &top).ok()?.then(|| cone_prefixes(&sparse.patterns))
        })?;
        Some((prefix, prefixes))
    });
    move |rel: &str| {
        let (prefix, prefixes) = context.as_ref()?;
        if prefix.is_empty() && rel.is_empty() {
            return Some(prefixes.clone());
        }
        let directory = Path::new(prefix).join(rel);
        Some(
            prefixes
                .iter()
                .filter(|p| {
                    let path = Path::new(p);
                    path != directory && path.starts_with(&directory)
                })
                .filter_map(|p| p.strip_prefix(prefix).map(str::to_owned))
                .collect(),
        )
    }
}

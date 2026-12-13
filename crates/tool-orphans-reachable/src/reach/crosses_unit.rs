//! `crosses_unit`: whether a use sits in another workspace unit than the symbol it reaches (server spec rule 60,
//! `from_outside`'s workspace boundary).

use std::collections::BTreeSet;

/// True when one of `files` (the files of a reach's uses) is in another unit than `target_file`, by `unit_of` (a
/// file's unit, `None` for a file in no unit). `None` and `Some` differ, so a use from no unit into one, or the
/// other way, crosses; two `None`s do not. `unit_of` is asked once per distinct file, since a real one reads the
/// manifests on every call.
pub(super) fn crosses_unit<'a>(
    unit_of: &dyn Fn(&str) -> Option<String>,
    target_file: &str,
    files: impl IntoIterator<Item = &'a str>,
) -> bool {
    let target = unit_of(target_file);
    let others: BTreeSet<&str> = files.into_iter().filter(|f| *f != target_file).collect();
    others.into_iter().any(|f| unit_of(f) != target)
}

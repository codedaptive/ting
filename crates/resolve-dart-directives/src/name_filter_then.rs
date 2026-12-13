//! `NameFilter::then`.

use crate::name_filter::NameFilter;

impl NameFilter {
    /// `self`, then `next`: a name gets through when both let it (fork `composeFilters`, `dart-libraries.ts:47-53`).
    /// Two `show` lists keep the names both show; two `hide` lists hide what either hides.
    pub fn then(&self, next: &Self) -> Self {
        let show = match (&self.show, &next.show) {
            (Some(a), Some(b)) => Some(a.intersection(b).cloned().collect()),
            (a, b) => a.clone().or_else(|| b.clone()),
        };
        let hide = match (&self.hide, &next.hide) {
            (Some(a), Some(b)) => Some(a.union(b).cloned().collect()),
            (a, b) => a.clone().or_else(|| b.clone()),
        };
        Self::new(show, hide)
    }
}

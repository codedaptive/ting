//! Per-source limits and the final cut for `searchNodes` (queries.ts:1815-1911).

use super::search_limit::filtered_page_limit;
use super::search_limit::sqlite_limit;
use super::search_limit::SearchLimit;

/// Each source computes its budget only when selected, so unused arithmetic and SQL errors do not run.
pub(crate) struct SearchBudgets {
    pub(super) limit: SearchLimit,
    pub(super) has_fields: bool,
}

impl SearchBudgets {
    /// Retain the limit and field-filter mode without computing any source's budget.
    pub(crate) fn of(limit: SearchLimit, has_fields: bool) -> Self {
        Self { limit, has_fields }
    }

    /// Compute the FTS over-fetch only with a sidecar. JS limits use filtered-page equality with fields
    /// and SQLite coercion otherwise; a rejected SQLite limit skips FTS without dropping the reader.
    pub(crate) fn fts(&self) -> Option<usize> {
        match self.limit {
            SearchLimit::Count(n) => Some((n * 5).max(100)),
            SearchLimit::Js(value) => {
                // JavaScript Math.max propagates NaN rather than choosing its other argument.
                let take = if value.is_nan() {
                    value
                } else {
                    (value * 5.0).max(100.0)
                };
                if self.has_fields {
                    Some(filtered_page_limit(take))
                } else {
                    sqlite_limit(take).ok()
                }
            }
        }
    }

    /// Compute the filter-only page when selected: JS limits use filtered-page equality with fields
    /// and SQLite coercion otherwise, returning a rejected SQLite limit as the search's error.
    pub(crate) fn filter_only(&self) -> Result<usize, String> {
        match self.limit {
            SearchLimit::Count(n) => Ok(n * 5),
            SearchLimit::Js(value) if self.has_fields => Ok(filtered_page_limit(value * 5.0)),
            SearchLimit::Js(value) => sqlite_limit(value * 5.0),
        }
    }

    /// Compute LIKE's page only after its gate passes: JS limits use filtered-page equality with fields
    /// and SQLite coercion otherwise, returning a rejected SQLite limit as the search's error.
    pub(crate) fn like(&self) -> Result<usize, String> {
        match self.limit {
            SearchLimit::Count(n) => Ok(n),
            SearchLimit::Js(value) if self.has_fields => Ok(filtered_page_limit(value)),
            SearchLimit::Js(value) => sqlite_limit(value),
        }
    }

    /// The number of near names looked up without field filters: `slice(0, max(L*2, 50))`.
    /// Saturating float conversion gives its nonnegative endpoint; NaN keeps no names and +Infinity all.
    pub(crate) fn fuzzy_cap(&self) -> usize {
        match self.limit {
            SearchLimit::Count(n) => (n * 2).max(50),
            SearchLimit::Js(value) if value.is_nan() => 0,
            SearchLimit::Js(value) => (value * 2.0).max(50.0) as usize,
        }
    }

    /// Positive fractional limits stop at their ceiling; nonpositive limits stop before the first name.
    /// NaN and +Infinity never stop, represented by usize::MAX, regardless of field filters.
    pub(crate) fn fuzzy_stop(&self) -> usize {
        match self.limit {
            SearchLimit::Count(n) => n,
            SearchLimit::Js(value) if value.is_nan() => usize::MAX,
            SearchLimit::Js(value) => value.ceil() as usize,
        }
    }

    /// The guarded cut after rescoring: NaN never cuts, positive endpoints truncate toward zero, and negative
    /// endpoints drop a suffix of that truncated magnitude. The caller skips the cut for an empty raw query.
    pub(crate) fn kept(&self, len: usize) -> usize {
        match self.limit {
            SearchLimit::Count(n) => len.min(n),
            SearchLimit::Js(value) if value.is_nan() || len as f64 <= value => len,
            SearchLimit::Js(value) if value < 0.0 => len.saturating_sub((-value.trunc()) as usize),
            SearchLimit::Js(value) => len.min(value as usize),
        }
    }
}

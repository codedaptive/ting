// codechi:test zit
//! `SearchBudgets::of`: the constructor computes nothing; each source's budget is computed only when asked, so a
//! count whose arithmetic would overflow is fine for the sources that do not multiply it.

use super::search_budgets::SearchBudgets;
use super::search_limit::SearchLimit;

#[test]
fn a_count_of_usize_max_builds_and_its_like_budget_is_the_count() {
    // The usize path never multiplied for LIKE: `limit` as it is (queries.ts:2291).
    let budgets = SearchBudgets::of(SearchLimit::Count(usize::MAX), false);
    assert_eq!(budgets.like(), Ok(usize::MAX));
    assert_eq!(budgets.fuzzy_stop(), usize::MAX);
    assert_eq!(budgets.kept(3), 3);
}

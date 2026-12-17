// codechi:test zit
use super::super::explore_render_fixture_tests::group;
use super::*;
use crate::explore::diagnostics::get_explore_output_budget;
#[test]
fn named_excess_is_soft_rather_than_promised_twice() {
    let budget = get_explore_output_budget(1);
    let mut f = group(vec![]);
    f.meta.named = true;
    assert_eq!(
        reservation_guarantee(&f, budget.max_output_chars, budget),
        (budget.max_output_chars * 7 + 5) / 10
    );
    f.meta.named = false;
    assert_eq!(reservation_guarantee(&f, 100, budget), 100);
}

// codechi:test zit
//! `DEPRIORITIZED_NAME_BONUS_SCALE`: the fork's `__tests__/deprioritize-config.test.ts` (the constant is derived).

use crate::search::scoring::name_match_bonus;
use crate::search::scoring::DEPRIORITIZED_NAME_BONUS_SCALE;

#[test]
fn keeps_a_damped_exact_match_above_the_prefix_arm() {
    assert_eq!(name_match_bonus("child", "child"), 80);
    assert!(name_match_bonus("children", "child") < 40);
    assert!(80.0 * DEPRIORITIZED_NAME_BONUS_SCALE - 15.0 > 40.0);
}

#[test]
fn would_fail_at_the_originally_proposed_0_25() {
    assert!(80.0 * 0.25 - 15.0 < 40.0);
}

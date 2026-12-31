// codechi:test rit
use super::call_site_side_effects::call_site_side_effects;
use ::extract::ArgSideEffectsAnswer;

#[test]
fn zut_call_site_side_effects() {
    let rows = [
        (ArgSideEffectsAnswer::Args(vec![]), false),
        (ArgSideEffectsAnswer::Args(vec![false, false]), false),
        (ArgSideEffectsAnswer::Args(vec![false, true]), true),
        (ArgSideEffectsAnswer::NoCall, true),
        (ArgSideEffectsAnswer::Unsupported, true),
    ];
    for (answer, expected) in rows {
        assert_eq!(call_site_side_effects(&answer), expected, "{answer:?}");
    }
}

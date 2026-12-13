use tool_explore_decimal::js_fixed;
use tool_explore_decimal::FixedPrecision::*;
#[test]
fn exact_ties_round_away_from_zero_without_creating_false_ties() {
    assert_eq!(js_fixed(1.25, One), "1.3");
    assert_eq!(js_fixed(-1.25, One), "-1.3");
    assert_eq!(js_fixed(1.125, Two), "1.13");
    assert_eq!(js_fixed(0.015625, Five), "0.01563");
    assert_eq!(js_fixed(2.55, One), "2.5");
    assert_eq!(js_fixed(1.005, Two), "1.00");
    assert_eq!(js_fixed(0.0, One), "0.0");
    assert_eq!(js_fixed(-0.0, One), "0.0");
    assert_eq!(js_fixed(-0.01, One), "-0.0");
    assert_eq!(js_fixed(f64::from_bits(1), Five), "0.00000");
}
#[test]
fn large_and_nonfinite_values_match_js_spellings() {
    assert_eq!(js_fixed(1e21, One), "1e+21");
    assert_eq!(js_fixed(-1e21, Two), "-1e+21");
    assert_eq!(js_fixed(f64::NAN, One), "NaN");
    assert_eq!(js_fixed(f64::INFINITY, Two), "Infinity");
    assert_eq!(js_fixed(f64::NEG_INFINITY, Five), "-Infinity");
}

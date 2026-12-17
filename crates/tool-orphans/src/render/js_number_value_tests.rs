// codechi:test zut
use super::js_number_value;

#[test]
fn integral_values_print_without_a_fraction() {
    for (x, text) in [(1.0, "1"), (0.0, "0"), (-0.0, "0"), (-3.0, "-3"), (20.0, "20")] {
        assert_eq!(js_number_value(x).to_string(), text, "{x}");
    }
}

#[test]
fn fractional_values_print_in_shortest_form() {
    for (x, text) in [(0.4, "0.4"), (0.7, "0.7"), (0.95, "0.95"), (-0.5, "-0.5")] {
        assert_eq!(js_number_value(x).to_string(), text, "{x}");
    }
}

#[test]
fn non_finite_values_are_null() {
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(js_number_value(x).to_string(), "null", "{x}");
    }
}

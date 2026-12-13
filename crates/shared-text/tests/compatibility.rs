use shared_text::*;

#[test]
fn paths_keep_relative_parents_and_stop_at_an_absolute_root() {
    for (path, expected) in [
        ("a//./b/../", "a/"),
        ("x/../../y", "../y"),
        ("/x/../../y", "/y"),
        ("a/..", "."),
        ("a/../", "./"),
        ("/a/..", "/"),
    ] {
        assert_eq!(posix_normalize(path), expected, "{path}");
    }
}

#[test]
fn a_prefix_counts_utf16_units_without_splitting_a_pair() {
    assert_eq!(utf16_prefix("é🌿x", 2), "é");
    assert_eq!(utf16_prefix("é🌿x", 3), "é🌿");
}

#[test]
fn names_sort_by_punctuation_then_digits_then_letters_with_case_breaking_ties() {
    let mut names = ["Á", "z", "B", "a", "-", "_", "A", "0", "aa", "b"];
    names.sort_by(|a, b| locale_compare(a, b));
    assert_eq!(names, ["_", "-", "0", "a", "A", "aa", "b", "B", "z", "Á"]);
}

#[test]
fn javascript_numbers_switch_notation_at_the_decimal_boundaries() {
    for (value, expected) in [
        (-0.0, "0"),
        (1e-7, "1e-7"),
        (1e-6, "0.000001"),
        (1e20, "100000000000000000000"),
        (1e21, "1e+21"),
        (0.1 + 0.2, "0.30000000000000004"),
        (f64::NEG_INFINITY, "-Infinity"),
        (f64::NAN, "NaN"),
    ] {
        assert_eq!(js_number_string(value), expected);
    }
}

#[test]
fn timestamps_count_back_before_the_epoch_and_include_leap_days() {
    assert_eq!(iso_utc(-1), "1969-12-31T23:59:59.999Z");
    assert_eq!(iso_utc(951_782_400_000), "2000-02-29T00:00:00.000Z");
}

use tool_support_text::follow_up_name;
#[test]
fn only_method_identifiers_gain_an_owner() {
    for (kind, owner, expected) in [
        ("method", "$app", "$app.run"),
        ("method", "_Internal", "_Internal.run"),
        ("function", "Outer", "run"),
        ("method", "src/file.py", "run"),
        ("method", "9Lives", "run"),
        ("method", "my-mod", "run"),
    ] {
        assert_eq!(follow_up_name("run", kind, Some(&format!("{owner}::run"))), expected);
    }
    assert_eq!(follow_up_name("run", "method", None), "run");
}
use tool_support_text::megabytes_fixed_two;

#[test]
fn rounds_to_two_places_with_ties_up_as_to_fixed() {
    assert_eq!(megabytes_fixed_two(0), "0.00");
    assert_eq!(megabytes_fixed_two(1024 * 1024), "1.00");
    // 0.125 MiB and 0.375 MiB are exact ties: toFixed(2) gives "0.13" and "0.38".
    assert_eq!(megabytes_fixed_two(131_072), "0.13");
    assert_eq!(megabytes_fixed_two(393_216), "0.38");
    assert_eq!(megabytes_fixed_two(5_242_879), "5.00");
    assert_eq!(megabytes_fixed_two(123_456_789), "117.74");
}

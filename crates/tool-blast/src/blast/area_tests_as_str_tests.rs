// codechi:test zut
use super::AreaTests;

#[test]
fn names_every_test_signal() {
    let names: Vec<&str> = [
        AreaTests::Changed,
        AreaTests::Stale,
        AreaTests::Untested,
        AreaTests::Na,
    ]
    .iter()
    .map(|t| t.as_str())
    .collect();
    assert_eq!(names, ["changed", "stale", "none", "na"]);
}

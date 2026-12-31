// codechi:test zit
use super::test_headline::test_headline;
use crate::blast::AreaTests;
use crate::test_support::{area, report};

#[test]
fn untested_areas_lead_then_stale_then_updated() {
    let mut r = report();
    r.areas = vec![
        area("c", AreaTests::Stale),
        area("a", AreaTests::Untested),
        area("u", AreaTests::Changed),
        area("b", AreaTests::Untested),
        area("v", AreaTests::Changed),
        area("n", AreaTests::Na),
    ];
    assert_eq!(
        test_headline(&r).as_deref(),
        Some("Tests: **no test reaches a, b**; c has tests the diff did not touch; 2 areas updated their tests.")
    );
}

#[test]
fn plural_stale_and_single_updated_area() {
    let mut r = report();
    r.areas = vec![
        area("c", AreaTests::Stale),
        area("d", AreaTests::Stale),
        area("u", AreaTests::Changed),
    ];
    assert_eq!(
        test_headline(&r).as_deref(),
        Some("Tests: c, d have tests the diff did not touch; 1 area updated its tests.")
    );
}

#[test]
fn no_areas_or_only_na_areas_have_no_test_line() {
    assert_eq!(test_headline(&report()), None);
    let mut r = report();
    r.areas = vec![area("n", AreaTests::Na)];
    assert_eq!(test_headline(&r), None);
}

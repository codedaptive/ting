// codechi:test rit
use super::{build_explore_copybooks::build_explore_copybooks, explore_test_fixture::project};
#[test]
fn rit_non_cobol_names_do_not_invent_include_sites() {
    let fixture = project();
    assert!(build_explore_copybooks(&fixture.open(), "alphaFlow", None)
        .unwrap()
        .is_empty());
}

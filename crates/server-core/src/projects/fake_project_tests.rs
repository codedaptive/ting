// codechi:test zut
use super::FakeProject;

#[test]
fn two_fakes_for_one_root_are_equal() {
    let a = FakeProject { root: "/r".into() };
    assert_eq!(a.clone(), FakeProject { root: "/r".into() });
}

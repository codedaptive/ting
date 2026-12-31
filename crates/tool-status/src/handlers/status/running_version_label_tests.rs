// codechi:test zut
use super::running_version_label::running_version_label;

#[test]
fn zut_running_version_adds_a_v_prefix() {
    assert_eq!(running_version_label("0.1.0", 28), "v0.1.0 (extraction 28)");
}

#[test]
fn zut_running_version_removes_only_one_leading_v() {
    assert_eq!(running_version_label("v1.6.2", 28), "v1.6.2 (extraction 28)");
    assert_eq!(running_version_label("vv1", 3), "vv1 (extraction 3)");
}

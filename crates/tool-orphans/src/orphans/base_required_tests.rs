// codechi:test zut
use super::base_required;

#[test]
fn zut_missing_base_returns_required_message() {
    assert_eq!(
        base_required(None),
        Some("✗ --base <ref> is required: orphans lists the symbols added since the merge base of that ref and HEAD")
    );
}

#[test]
fn zut_empty_base_returns_required_message() {
    assert_eq!(
        base_required(Some("")),
        Some("✗ --base <ref> is required: orphans lists the symbols added since the merge base of that ref and HEAD")
    );
}

#[test]
fn zut_present_base_returns_none() {
    assert_eq!(base_required(Some("main")), None);
}

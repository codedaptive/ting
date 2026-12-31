// codechi:test zut
use super::index_build_label::index_build_label;

#[test]
fn zut_version_without_prefix() {
    assert_eq!(
        index_build_label(Some("1.6.2"), Some(28)),
        "Ting v1.6.2 (extraction 28)"
    );
}

#[test]
fn zut_version_with_prefix() {
    assert_eq!(
        index_build_label(Some("v1.6.2"), Some(28)),
        "Ting v1.6.2 (extraction 28)"
    );
}

#[test]
fn zut_only_one_leading_v_is_removed() {
    assert_eq!(
        index_build_label(Some("vv1.6.2"), Some(28)),
        "Ting vv1.6.2 (extraction 28)"
    );
}

#[test]
fn zut_unknown_extraction() {
    assert_eq!(
        index_build_label(Some("1.6.2"), None),
        "Ting v1.6.2 (extraction unknown)"
    );
}

#[test]
fn zut_missing_version() {
    assert_eq!(
        index_build_label(None, Some(27)),
        "an earlier Ting version (extraction 27)"
    );
}

#[test]
fn zut_empty_version_and_unknown_extraction() {
    assert_eq!(
        index_build_label(Some(""), None),
        "an earlier Ting version (extraction unknown)"
    );
}

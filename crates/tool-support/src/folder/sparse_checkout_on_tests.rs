// codechi:test zut
use std::path::Path;

use ::ccvcslib::VcsError;

use super::sparse_checkout_on::sparse_checkout_on;
use super::sparse_head_test_support::SparseHead;

#[test]
fn sparse_checkout_on_resolves_sparse_state_and_configuration() {
    let cases = [
        ("sparse", SparseHead::default(), Ok(true)),
        ("covering true", SparseHead { checkout_covering: true, ..Default::default() }, Ok(true)),
        ("covering Yes", SparseHead { checkout_covering: true, config_value: Some("Yes"), ..Default::default() }, Ok(true)),
        ("covering on", SparseHead { checkout_covering: true, config_value: Some("on"), ..Default::default() }, Ok(true)),
        ("covering 1", SparseHead { checkout_covering: true, config_value: Some("1"), ..Default::default() }, Ok(true)),
        ("covering 2", SparseHead { checkout_covering: true, config_value: Some("2"), ..Default::default() }, Ok(true)),
        ("disabled off", SparseHead { checkout_off: true, config_value: Some("off"), ..Default::default() }, Ok(false)),
        ("disabled false", SparseHead { checkout_off: true, ..Default::default() }, Ok(false)),
        ("disabled zero", SparseHead { checkout_off: true, config_value: Some("0"), ..Default::default() }, Ok(false)),
        ("no setting", SparseHead { checkout_off: true, config_missing: true, ..Default::default() }, Ok(false)),
        ("sparse unavailable", SparseHead { sparse_error: Some(VcsError::Unavailable), ..Default::default() }, Err(VcsError::Unavailable)),
        ("config unavailable", SparseHead { checkout_off: true, config_error: Some(VcsError::Unavailable), ..Default::default() }, Err(VcsError::Unavailable)),
    ];
    for (name, vcs, expected) in cases {
        assert_eq!(sparse_checkout_on(&vcs, Path::new("/repo")), expected, "{name}");
    }
}

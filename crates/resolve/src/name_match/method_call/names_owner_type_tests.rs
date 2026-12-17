// codechi:test rit
//! A receiver named after a method's owner.

use super::names_owner_type::names_owner_type;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn method(qn: &str) -> ::shared::Node {
    node(
        "m",
        NodeKind::Method,
        "m",
        qn,
        "A.swift",
        Language::Swift,
        1,
    )
}

#[test]
fn the_last_segment_names_the_owner_case_and_number_aside() {
    assert!(names_owner_type("cbsecurity", &method("CBSecurity::m")));
    assert!(names_owner_type(
        "self.executor1",
        &method("Kit::Executor::m")
    ));
    assert!(names_owner_type("urlsMap", &method("pkg.URLsMap::m")));
}

#[test]
fn another_name_or_no_owner() {
    assert!(!names_owner_type("cache", &method("ImageCache::m")));
    assert!(!names_owner_type("m", &method("m")));
}

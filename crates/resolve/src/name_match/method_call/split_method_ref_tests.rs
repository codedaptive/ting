// codechi:test zut
//! A member call's receiver and method.

use super::split_method_ref::split_method_ref;

#[test]
fn a_dotted_receiver_splits_at_its_last_dot() {
    assert_eq!(
        split_method_ref("store.contains"),
        Some(("store", "contains", true))
    );
    assert_eq!(
        split_method_ref("self.cache.get"),
        Some(("self.cache", "get", true))
    );
    assert_eq!(
        split_method_ref("SDImageCache.storeImage:"),
        Some(("SDImageCache", "storeImage:", true))
    );
    assert_eq!(
        split_method_ref("obj.setX:y:"),
        Some(("obj", "setX:y:", true))
    );
}

#[test]
fn a_class_path_with_one_word_each_side() {
    assert_eq!(
        split_method_ref("Logger::log"),
        Some(("Logger", "log", false))
    );
    assert_eq!(split_method_ref("a::b::c"), None);
}

#[test]
fn other_shapes() {
    assert_eq!(split_method_ref("Foo().bar"), None);
    assert_eq!(split_method_ref("bare"), None);
    assert_eq!(split_method_ref(".bar"), None);
    assert_eq!(split_method_ref("a.b:c"), None);
    assert_eq!(split_method_ref("a.$b"), None);
}

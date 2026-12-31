// codechi:test rit
//! A receiver typed as a member of the class around the call.

use super::infer_member_receiver_type::infer_member_receiver_type;
use crate::test_support::swift_project;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

const FILE: &str = "class ImageCacheTests {
    var cache: ImageCache!

    func testCachedType() {
        _ = cache.imageCachedType(forKey: \"a\")
        _ = self.cache.imageCachedType(forKey: \"b\")
    }
    func shadowed() {
        let cache = Other()
        cache.run()
    }
}
func outside() {
    cache.run()
}
";

fn infer(receiver: &str, line: u32) -> Option<String> {
    let ctx = swift_project(&[("Tests/A/T.swift", FILE)]);
    let r = uref(
        "c",
        "x.y",
        EdgeKind::Calls.into(),
        "Tests/A/T.swift",
        Language::Swift,
        line,
    );
    infer_member_receiver_type(receiver, &r, &ctx)
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_property_of_the_class_around_the_call_with_or_without_self() {
    assert_eq!(infer("cache", 5).as_deref(), Some("ImageCache"));
    assert_eq!(infer("self.cache", 6).as_deref(), Some("ImageCache"));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_local_of_the_name_shadows_it_and_outside_a_class_nothing() {
    assert_eq!(infer("cache", 10), None);
    assert_eq!(infer("cache", 14), None);
    assert_eq!(infer("a.b", 5), None);
}

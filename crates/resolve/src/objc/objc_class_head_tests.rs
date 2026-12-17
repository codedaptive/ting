// codechi:test zut
//! The `@interface` / `@implementation` head a line opens with (fork name-matcher.ts:8525-8535).

use super::objc_class_head::objc_class_head;

fn head(line: &str) -> Option<(String, bool, String, Option<String>)> {
    objc_class_head(line).map(|(end, interface, class, category)| (line[end..].to_string(), interface, class, category))
}

#[test]
fn zut_an_interface_head_and_what_follows_it() {
    assert_eq!(
        head("@interface OFHTTPResponse : OFObject"),
        Some((": OFObject".into(), true, "OFHTTPResponse".into(), None))
    );
    assert_eq!(
        head("NS_SWIFT_NAME(Foo) @interface Foo <Bar> {"),
        Some(("{".into(), true, "Foo".into(), None))
    );
}

#[test]
fn zut_an_implementation_head() {
    assert_eq!(head("@implementation Widget"), Some(("".into(), false, "Widget".into(), None)));
}

#[test]
fn zut_a_class_extension_has_an_empty_category_and_a_category_its_name() {
    assert_eq!(head("@interface Foo ()"), Some(("".into(), true, "Foo".into(), Some("".into()))));
    assert_eq!(head("@interface Foo (Extras)"), Some(("".into(), true, "Foo".into(), Some("Extras".into()))));
}

#[test]
fn zut_no_head_on_other_lines() {
    assert_eq!(head("- (void)refresh;"), None);
    assert_eq!(head("// @interface Foo"), None);
    assert_eq!(head("@protocol Foo"), None);
}

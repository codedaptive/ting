// codechi:test zut
//! The property a whole `@property` declaration declares (fork name-matcher.ts:8489-8491).

use super::objc_member_property::objc_member_property;

fn read(declaration: &str) -> Option<(String, String)> {
    objc_member_property(declaration)
}

#[test]
fn zut_attributes_macros_and_qualifiers_pass() {
    assert_eq!(read("@property (nonatomic, copy) OFArray *cookies;"), Some(("cookies".into(), "OFArray".into())));
    assert_eq!(
        read("@property OF_NULLABLE_PROPERTY (copy, nonatomic)     OFArray *trailerFields;"),
        Some(("trailerFields".into(), "OFArray".into()))
    );
    assert_eq!(
        read("@property (weak, nonatomic) IBOutlet Gadget *imageView1;"),
        Some(("imageView1".into(), "Gadget".into()))
    );
    assert_eq!(
        read("@property (nullable) NSArray<NSString *> * _Nullable names;"),
        Some(("names".into(), "NSArray".into()))
    );
}

/// Fork bug, ported as the fork has it: with no attribute list, the attribute-macro part
/// (`(?:[A-Z][A-Z0-9_]+\s*)*`, name-matcher.ts:8491 at 4fdda779) takes a class's leading capitals as a macro when the
/// rest still reads as a class, so `@property OFArray *a;` declares an `Array`.
#[test]
fn zut_fork_bug_a_class_s_leading_capitals_read_as_a_macro_without_an_attribute_list() {
    assert_eq!(read("@property OFArray *a;"), Some(("a".into(), "Array".into())));
    assert_eq!(read("@property NSString *name;"), Some(("name".into(), "String".into())));
    assert_eq!(read("@property Widget *w;"), Some(("w".into(), "Widget".into())));
}

/// The correct answer for the fork bug above: a class keeps its leading capitals.
#[test]
#[ignore = "fork bug (attribute-macro part takes a class's capitals, nm:8491 at 4fdda779): correct answer"]
fn zut_correct_a_class_keeps_its_leading_capitals_without_an_attribute_list() {
    assert_eq!(read("@property OFArray *a;"), Some(("a".into(), "OFArray".into())));
    assert_eq!(read("@property NSString *name;"), Some(("name".into(), "NSString".into())));
}

#[test]
fn zut_no_property_of_no_class_pointer_type() {
    assert_eq!(read("@property int count;"), None);
    assert_eq!(read("@property (weak) id delegate;"), None);
    assert_eq!(read("@propertyX OFArray *a;"), None);
}

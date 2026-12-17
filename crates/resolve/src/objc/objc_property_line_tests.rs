// codechi:test rit
//! One body line of an `@interface` (fork name-matcher.ts:8577-8584).

use std::collections::HashMap;

use super::objc_member_scan::ObjcMemberScan;
use super::objc_property_line::objc_property_line;

fn scan(category: Option<&str>) -> ObjcMemberScan {
    let mut s = ObjcMemberScan {
        class: Some("S".into()),
        in_interface: true,
        category: category.map(str::to_string),
        ..ObjcMemberScan::default()
    };
    s.tables.insert("S".into(), Default::default());
    s
}

fn props(list: &[(&str, &str, bool)]) -> HashMap<String, (String, bool)> {
    list.iter().map(|(k, v, c)| ((*k).into(), ((*v).into(), *c))).collect()
}

#[test]
fn zut_a_declaration_is_joined_over_its_lines_until_its_semicolon() {
    let mut s = scan(None);
    objc_property_line(&mut s, "@property OF_NULLABLE_PROPERTY (copy, nonatomic)");
    assert_eq!(s.property.as_deref(), Some("@property OF_NULLABLE_PROPERTY (copy, nonatomic)"));
    assert!(s.tables["S"].properties.is_empty());
    objc_property_line(&mut s, "    OFArray *trailerFields;");
    assert_eq!(s.property, None);
    assert_eq!(s.tables["S"].properties, props(&[("trailerFields", "OFArray", false)]));
}

#[test]
fn zut_an_unended_declaration_is_read_at_400_units() {
    let mut s = scan(None);
    objc_property_line(&mut s, "@property (copy) OFArray *long");
    objc_property_line(&mut s, &" ".repeat(400));
    assert_eq!(s.property, None);
    assert_eq!(s.tables["S"].properties, props(&[("long", "OFArray", false)]));
}

#[test]
fn zut_a_category_s_property_is_marked_an_extension_s_is_not() {
    let mut s = scan(Some("Extras"));
    objc_property_line(&mut s, "@property (copy) OFString *extra;");
    assert_eq!(s.tables["S"].properties, props(&[("extra", "OFString", true)]));
    let mut s = scan(Some(""));
    objc_property_line(&mut s, "@property (copy) OFString *pending;");
    assert_eq!(s.tables["S"].properties, props(&[("pending", "OFString", false)]));
}

#[test]
fn zut_other_lines_and_a_later_namesake_are_passed_over() {
    let mut s = scan(None);
    objc_property_line(&mut s, "- (void)refresh;");
    assert_eq!(s.property, None);
    objc_property_line(&mut s, "@property (copy) OFArray *a;");
    objc_property_line(&mut s, "@property (copy) OFString *a;");
    assert_eq!(s.tables["S"].properties, props(&[("a", "OFArray", false)]));
}

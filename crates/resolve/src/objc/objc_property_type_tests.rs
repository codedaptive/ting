// codechi:test zit
//! A property's class up a hierarchy's member tables (fork `propertyType`, name-matcher.ts:8646-8654).

use super::objc_class_members::ObjcClassMembers;
use super::objc_property_type::objc_property_type;

fn table(props: &[(&str, &str, bool)]) -> ObjcClassMembers {
    let mut t = ObjcClassMembers::default();
    for (name, class, category) in props {
        t.properties.insert((*name).into(), ((*class).into(), *category));
    }
    t
}

/// The calling class (a header and a category file), then its superclass.
fn levels() -> Vec<Vec<ObjcClassMembers>> {
    vec![
        vec![table(&[("a", "OFArray", false)]), table(&[("extra", "OFString", true), ("a", "OFData", false)])],
        vec![table(&[("cookies", "OFDictionary", false), ("extra", "OFNumber", false)])],
    ]
}

#[test]
fn zut_from_the_calling_class_up_the_first_table_first() {
    let l = levels();
    assert_eq!(objc_property_type(&l, "a", false).as_deref(), Some("OFArray"));
    assert_eq!(objc_property_type(&l, "cookies", false).as_deref(), Some("OFDictionary"));
    assert_eq!(objc_property_type(&l, "extra", false).as_deref(), Some("OFString"));
    assert_eq!(objc_property_type(&l, "missing", false), None);
}

#[test]
fn zut_own_reads_only_the_calling_class_and_never_a_category_s() {
    let l = levels();
    assert_eq!(objc_property_type(&l, "a", true).as_deref(), Some("OFArray"));
    assert_eq!(objc_property_type(&l, "cookies", true), None);
    assert_eq!(objc_property_type(&l, "extra", true), None);
    assert_eq!(objc_property_type(&[], "a", true), None);
}

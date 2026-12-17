// codechi:test zit
//! A bare receiver's class as an instance variable up a hierarchy (fork name-matcher.ts:8656-8666).

use super::objc_class_members::ObjcClassMembers;
use super::objc_ivar_type::objc_ivar_type;

#[derive(Default)]
struct Spec<'a> {
    ivars: &'a [(&'a str, &'a str)],
    own: &'a [(&'a str, &'a str)],
    props: &'a [(&'a str, &'a str, bool)],
    synthesized: &'a [(&'a str, &'a str)],
}

fn table(spec: Spec) -> ObjcClassMembers {
    let pairs = |list: &[(&str, &str)]| list.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect();
    ObjcClassMembers {
        ivars: pairs(spec.ivars),
        own_ivars: pairs(spec.own),
        properties: spec.props.iter().map(|(k, v, c)| ((*k).into(), ((*v).into(), *c))).collect(),
        synthesized: pairs(spec.synthesized),
    }
}

/// The calling class, then its superclass.
fn levels() -> Vec<Vec<ObjcClassMembers>> {
    let calling = table(Spec {
        own: &[("_own", "OFString")],
        props: &[("trailers", "OFArray", false), ("extra", "OFNumber", true)],
        synthesized: &[("mPending", "pending")],
        ..Spec::default()
    });
    let superclass = table(Spec {
        ivars: &[("_headers", "OFDictionary")],
        own: &[("_hidden", "OFData")],
        props: &[("pending", "OFSet", false), ("cookies", "OFArray", false)],
        ..Spec::default()
    });
    vec![vec![calling], vec![superclass]]
}

#[test]
fn zut_an_ivar_from_the_class_up_own_ones_only_at_the_calling_class() {
    let l = levels();
    assert_eq!(objc_ivar_type(&l, "_own").as_deref(), Some("OFString"));
    assert_eq!(objc_ivar_type(&l, "_headers").as_deref(), Some("OFDictionary"));
    assert_eq!(objc_ivar_type(&l, "_hidden"), None);
}

#[test]
fn zut_a_synthesized_ivar_takes_its_property_s_class_from_any_level() {
    assert_eq!(objc_ivar_type(&levels(), "mPending").as_deref(), Some("OFSet"));
}

#[test]
fn zut_an_underscored_name_takes_the_calling_class_s_own_non_category_property() {
    let l = levels();
    assert_eq!(objc_ivar_type(&l, "_trailers").as_deref(), Some("OFArray"));
    assert_eq!(objc_ivar_type(&l, "_extra"), None);
    assert_eq!(objc_ivar_type(&l, "_cookies"), None);
}

#[test]
fn zut_a_bare_property_name_or_an_undeclared_name_is_no_ivar() {
    let l = levels();
    assert_eq!(objc_ivar_type(&l, "trailers"), None);
    assert_eq!(objc_ivar_type(&l, "_missing"), None);
    assert_eq!(objc_ivar_type(&[], "_own"), None);
}

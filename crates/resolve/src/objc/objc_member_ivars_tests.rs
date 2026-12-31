// codechi:test zut
//! The instance variables one ivar block line declares (fork name-matcher.ts:8487-8488,8561-8566).

use super::objc_member_ivars::objc_member_ivars;

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter().map(|(n, t)| ((*n).into(), (*t).into())).collect()
}

#[test]
fn zut_one_ivar_or_a_list() {
    assert_eq!(objc_member_ivars("\tOFDictionary *_headers;"), pairs(&[("_headers", "OFDictionary")]));
    assert_eq!(
        objc_member_ivars("\tOFArray *_trailers, *_parts;"),
        pairs(&[("_trailers", "OFArray"), ("_parts", "OFArray")])
    );
}

#[test]
fn zut_qualifiers_type_arguments_and_macros_pass() {
    assert_eq!(objc_member_ivars("  NSMapTable<id, id> *_registry;"), pairs(&[("_registry", "NSMapTable")]));
    assert_eq!(objc_member_ivars("OFArray OF_GENERIC(OFString *) *_names;"), pairs(&[("_names", "OFArray")]));
    assert_eq!(objc_member_ivars("IBOutlet UIView *_view;"), pairs(&[("_view", "UIView")]));
    assert_eq!(objc_member_ivars("NSString *_Nullable _name;"), pairs(&[("_name", "NSString")]));
}

#[test]
fn zut_no_ivar_of_no_class_pointer_type() {
    assert!(objc_member_ivars("int _count;").is_empty());
    assert!(objc_member_ivars("id _delegate;").is_empty());
    assert!(objc_member_ivars("").is_empty());
}

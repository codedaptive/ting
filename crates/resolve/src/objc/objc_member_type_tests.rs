// codechi:test zut
//! The class a member declaration writes (fork `OBJC_MEMBER_TYPE`, name-matcher.ts:8482-8486).

use super::objc_member_type::OBJC_MEMBER_TYPE;
use regex::Regex;

fn class(text: &str) -> Option<String> {
    let re = Regex::new(&format!("^{OBJC_MEMBER_TYPE}")).expect("pattern");
    re.captures(text).map(|c| c[1].to_string())
}

#[test]
fn zut_a_protocol_list_qualifier_or_macro_before_the_star() {
    assert_eq!(class("OFArray <OFHTTPClientDelegate> *").as_deref(), Some("OFArray"));
    assert_eq!(class("IBOutlet UIImageView *").as_deref(), Some("UIImageView"));
    assert_eq!(class("OFArray OF_GENERIC(OFString *) *").as_deref(), Some("OFArray"));
}

#[test]
fn zut_no_class_for_a_lowercase_type() {
    assert_eq!(class("foo *"), None);
}

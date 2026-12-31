// codechi:test zut
//! The ivars a `@synthesize` line backs its properties with (fork name-matcher.ts:8570-8574).

use super::objc_synthesized::objc_synthesized;

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter().map(|(i, p)| ((*i).into(), (*p).into())).collect()
}

#[test]
fn zut_a_named_ivar_or_the_property_s_own_name() {
    assert_eq!(objc_synthesized("@synthesize pending = mPending;"), pairs(&[("mPending", "pending")]));
    assert_eq!(
        objc_synthesized("  @synthesize host, port = _port;"),
        pairs(&[("host", "host"), ("_port", "port")])
    );
}

#[test]
fn zut_an_item_with_no_name_or_no_word_ivar_is_passed_over() {
    assert_eq!(objc_synthesized("@synthesize = mX, y = a.b;"), Vec::new());
    assert_eq!(objc_synthesized("@synthesize pending = mPending"), Vec::new());
    assert_eq!(objc_synthesized("@dynamic pending;"), Vec::new());
}

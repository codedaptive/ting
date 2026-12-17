// codechi:test rit
//! The CFML and Ruby untyped-receiver gate on the one method of a name. Expected values from fork
//! name-matcher.ts:25409-25414, 25432-25435 and :31757-31764.

use super::untyped_lone_guess_allowed::untyped_lone_guess_allowed;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn zut_untyped_lone_guess_allowed() {
    let key_exists =
        node("m", NodeKind::Method, "keyExists", "StructHelper::keyExists", "lib/StructHelper.cfc", Language::Cfscript, 2);
    let encrypt =
        node("m", NodeKind::Method, "legacy_encrypt", "WebPush::WebPushRequest::legacy_encrypt", "lib/r.rb", Language::Ruby, 2);
    for (receiver, only, allowed) in [
        ("this", &key_exists, true),
        ("structHelper", &key_exists, true),
        ("helper", &key_exists, true),
        ("server", &key_exists, false),
        ("variables.cache", &key_exists, false),
        ("self", &encrypt, true),
        ("self.class", &encrypt, true),
        ("web_push_request", &encrypt, true),
        ("request", &encrypt, true),
        ("HashConversions", &encrypt, false),
        ("node", &encrypt, false),
        ("value", &encrypt, false),
    ] {
        assert_eq!(untyped_lone_guess_allowed(receiver, only), allowed, "{receiver} for {}", only.name);
    }
}

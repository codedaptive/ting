// codechi:test zut
//! The sender-itself receiver test. Expected values from fork name-matcher.ts:25432.

use super::is_sender_receiver::is_sender_receiver;

#[test]
fn zut_is_sender_receiver() {
    for (receiver, sender) in [
        ("self", true),
        ("SELF", true),
        ("self.class", true),
        ("this", true),
        ("THIS", true),
        ("super", true),
        ("weakSelf", true),
        ("weak_self", true),
        ("strongSelf", true),
        ("Strong_Self", true),
        ("selfie", false),
        ("self.view", false),
        ("this.view", false),
        ("weak__self", false),
        ("myself", false),
        ("superview", false),
        ("server", false),
    ] {
        assert_eq!(is_sender_receiver(receiver), sender, "{receiver}");
    }
}

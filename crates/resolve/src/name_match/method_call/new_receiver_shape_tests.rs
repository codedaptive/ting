// codechi:test zut
use super::new_receiver_shape::new_receiver_shape;

// Fork name-matcher.ts:31160-31165: namespace constructor and method names are captured.
#[test]
fn zut_new_receiver_shape_namespace() {
    assert_eq!(new_receiver_shape("new m.Logger().info"), Some(("m.Logger", "info")));
}

// Fork name-matcher.ts:31165: ASCII word characters and dollars are accepted.
#[test]
fn zut_new_receiver_shape_dollar_and_underscore() {
    assert_eq!(new_receiver_shape("new $A.b_c().$d"), Some(("$A.b_c", "$d")));
}

// Fork name-matcher.ts:31165: the class capture allows dots at any position.
#[test]
fn zut_new_receiver_shape_dots_in_class() {
    assert_eq!(new_receiver_shape("new .a().m"), Some((".a", "m")));
    assert_eq!(new_receiver_shape("new a.().m"), Some(("a.", "m")));
    assert_eq!(new_receiver_shape("new a..b().m"), Some(("a..b", "m")));
}

macro_rules! rejects_shape {
    ($name:ident, $input:expr) => {
        // Fork name-matcher.ts:31165: the whole reference must match the ASCII-only shape.
        #[test]
        fn $name() {
            assert_eq!(new_receiver_shape($input), None);
        }
    };
}

rejects_shape!(zut_new_receiver_shape_rejects_arguments, "new a(b)().c");
rejects_shape!(zut_new_receiver_shape_rejects_trailing_member, "new X().y.z");
rejects_shape!(zut_new_receiver_shape_rejects_capital_new, "New X().y");
rejects_shape!(zut_new_receiver_shape_rejects_empty_method, "new X().");
rejects_shape!(zut_new_receiver_shape_rejects_missing_space, "newX().y");
rejects_shape!(zut_new_receiver_shape_rejects_empty_class, "new ().y");
rejects_shape!(zut_new_receiver_shape_rejects_non_ascii_class, "new É().y");
rejects_shape!(zut_new_receiver_shape_rejects_non_ascii_method, "new X().é");

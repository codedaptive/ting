// codechi:test zut
use super::word_in_name;

macro_rules! rows {
    ($(($test:ident, $test_name:expr, $name:expr, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $test() { assert_eq!(word_in_name($test_name, $name), $expected); })+
    };
}

rows!(
    (zut_word_suffix, "test_get", "get", Some((5, 8))),
    (zut_word_prefix, "get_returns_none", "get", Some((0, 3))),
    (zut_word_getter, "test_getter", "get", None),
    (zut_word_uppercase, "test_Get", "Get", Some((5, 8))),
    (zut_word_camel, "GetUser", "Get", None),
    (zut_word_test_camel, "test_GetUser", "Get", None),
    (zut_word_test_prefix, "TestGet", "Get", None),
);

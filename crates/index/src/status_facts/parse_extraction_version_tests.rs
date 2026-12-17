// codechi:test zut
use super::parse_extraction_version;

macro_rules! version_test {
    ($name:ident, $raw:expr, $expected:expr) => {
        #[test]
        fn $name() {
            // fork index.ts:2197-2202
            assert_eq!(parse_extraction_version($raw), $expected);
        }
    };
}

version_test!(zut_decimal, Some("28"), Some(28));
version_test!(zut_leading_whitespace, Some(" 28"), Some(28));
version_test!(zut_trailing_letters, Some("28abc"), Some(28));
version_test!(zut_negative, Some("-3"), Some(-3));
version_test!(zut_positive_sign, Some("+7"), Some(7));
version_test!(zut_letters_only, Some("abc"), None);
version_test!(zut_empty, Some(""), None);
version_test!(zut_absent, None, None);
version_test!(zut_leading_byte_order_mark, Some("\u{feff}28"), Some(28));
version_test!(zut_past_i64, Some("99999999999999999999"), None);

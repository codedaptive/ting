// codechi:test zut
use super::python_joined_value;

mod integration {
    use super::*;
    // Fork name-matcher.ts:28042-28053; line numbers are one-based.
    #[test]
    fn zit_joined_value_consumes_only_closed_continuation() {
        let lines = vec!["x = C(".into(), "    a, f(b))".into(), "other = 2".into()];
        assert_eq!(python_joined_value(&lines, 1, "C(", 3), ("C( a, f(b))".into(), 2));
        assert_eq!(python_joined_value(&lines, 1, "C()", 3), ("C()".into(), 1));
    }

    #[test]
    fn zit_joined_value_does_not_consume_unrepairable_or_unclosed() {
        let lines = vec!["x = 'oops".into(), "other = 2".into()];
        assert_eq!(python_joined_value(&lines, 1, "'oops", 2), ("'oops".into(), 1));
        assert_eq!(python_joined_value(&lines, 1, "C(", 2), ("C(".into(), 1));
    }
}

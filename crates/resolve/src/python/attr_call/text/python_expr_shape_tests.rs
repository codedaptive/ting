// codechi:test zut
use super::python_expr_shape;

mod integration {
    use super::*;
    // Fork name-matcher.ts:27965-27967.
    #[test]
    fn zit_expr_shape_discards_open_state() {
        assert_eq!(python_expr_shape("C(1)"), Some("C()".into()));
        assert_eq!(python_expr_shape("C("), None);
    }
}

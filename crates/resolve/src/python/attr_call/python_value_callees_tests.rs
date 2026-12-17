// codechi:test zut
use super::python_value_callees;

mod integration {
    use super::*;
    // Fork name-matcher.ts:28060-28066.
    #[test]
    fn zit_value_callees_whole_calls_and_conditional_arms() {
        assert_eq!(python_value_callees("await make()"), vec!["make"]);
        assert_eq!(python_value_callees("A() if t else pkg.make()"), vec!["A", "pkg.make"]);
        assert!(python_value_callees("Pool().acquire()").is_empty());
    }
}

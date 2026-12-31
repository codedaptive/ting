// codechi:test zut
use super::python_bound_in_def;

mod integration {
    use super::*;
    #[test]
    fn zit_pin_for_target_ascii_boundary_and_cache_keys() {
        let lines = ["def f():", "    for nameé in items:", "        pass", "    use()"].map(String::from);
        assert!(!python_bound_in_def(&lines, 1, 4, "name", false));
        assert!(!python_bound_in_def(&lines, 1, 4, "other", false));
        let lines = ["def f():", "    for names in items:", "        pass", "    use()"].map(String::from);
        assert!(!python_bound_in_def(&lines, 1, 4, "name", false));
        assert!(python_bound_in_def(&lines, 1, 4, "names", false));
    }

    #[test]
    fn zit_pin_as_target_ascii_boundary_and_cache_keys() {
        let lines = ["def f():", "    with resource as nameé:", "        pass", "    use()"].map(String::from);
        assert!(python_bound_in_def(&lines, 1, 4, "name", false));
        assert!(!python_bound_in_def(&lines, 1, 4, "other", false));
        let lines = ["def f():", "    with resource as names:", "        pass", "    use()"].map(String::from);
        assert!(!python_bound_in_def(&lines, 1, 4, "name", false));
        assert!(python_bound_in_def(&lines, 1, 4, "names", false));
    }

    #[test]
    fn zit_pin_for_and_as_escape_metacharacters() {
        let for_lines = ["def f():", "    for axb in items:", "        pass", "    use()"].map(String::from);
        assert!(!python_bound_in_def(&for_lines, 1, 4, "a.b", false));
        assert!(python_bound_in_def(&for_lines, 1, 4, "axb", false));
        let as_lines = ["def f():", "    with resource as axb:", "        pass", "    use()"].map(String::from);
        assert!(!python_bound_in_def(&as_lines, 1, 4, "a.b", false));
        assert!(python_bound_in_def(&as_lines, 1, 4, "axb", false));
    }

    #[test]
    fn zit_pin_walrus_ascii_prefix_boundary() {
        let lines = ["def f():", "    if (éname := value):", "        pass", "    use()"].map(String::from);
        assert!(python_bound_in_def(&lines, 1, 4, "name", false));
        assert!(!python_bound_in_def(&lines, 1, 4, "other", false));
        let lines = ["def f():", "    if (obj.name := value):", "        pass", "    use()"].map(String::from);
        assert!(!python_bound_in_def(&lines, 1, 4, "name", false));
    }

    #[test]
    fn zit_pin_walrus_escapes_names_and_cache_keys() {
        let lines = ["def f():", "    if (axb := value):", "        pass", "    use()"].map(String::from);
        assert!(!python_bound_in_def(&lines, 1, 4, "a.b", false));
        assert!(python_bound_in_def(&lines, 1, 4, "axb", false));
        let lines = ["def f():", "    if (a.b := value):", "        pass", "    use()"].map(String::from);
        assert!(python_bound_in_def(&lines, 1, 4, "a.b", false));
        assert!(!python_bound_in_def(&lines, 1, 4, "axb", false));
    }

    // Fork name-matcher.ts:28214-28234.
    #[test]
    fn zit_bound_in_def_parameters_and_statement_targets() {
        for statement in ["    name = 1", "    for name in items:", "    with thing as name:", "    if (name := value):", "    def name():"] {
            let lines = ["def f(arg):", statement, "    use()"].map(String::from);
            assert!(python_bound_in_def(&lines, 1, 3, "name", true), "{statement}");
        }
        let lines = ["def f(name):", "    pass"].map(String::from);
        assert!(python_bound_in_def(&lines, 1, 3, "name", true));
        assert!(!python_bound_in_def(&lines, 1, 3, "name", false));
    }

    #[test]
    fn zit_bound_in_def_ignores_imports_and_nested_body() {
        let lines = ["def f():", "    import pkg as name", "    def inner():", "        name = 1", "    use()"].map(String::from);
        assert!(!python_bound_in_def(&lines, 1, 5, "name", true));
    }
}

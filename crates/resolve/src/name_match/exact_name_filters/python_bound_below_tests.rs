// codechi:test rit
use super::python_bound_below;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};
use std::collections::HashMap;

/// Fork name-matcher.ts:4843: a from-imported name is not a local binding even if assigned.
#[test]
fn zut_python_bound_below_import_wins_over_assignment() {
    let lines = ["red = 1".to_string()];
    assert_eq!(python_bound_below("red", None, &lines, &[true], &HashMap::from([("red".into(), "pkg".into())])), None);
}

mod integration {
    use super::*;

    #[test]
    fn zit_regex_once_u2_binding_patterns_keep_names_distinct() {
        let f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 1);
        let imports = HashMap::new();
        let params = ["def f(redder: int,", "      red: int):", "    pass"].map(String::from);
        assert_eq!(python_bound_below("red", Some(&f), &params, &[true; 3], &imports), Some(-1));
        assert_eq!(python_bound_below("blue", Some(&f), &params, &[true; 3], &imports), None);
        let targets = ["def f():", "    for redder in xs: pass; for red in ys: pass"].map(String::from);
        assert_eq!(python_bound_below("red", Some(&f), &targets, &[true; 2], &imports), Some(1));
        assert_eq!(python_bound_below("blue", Some(&f), &targets, &[true; 2], &imports), None);
        let assigns = ["def f():", "    redder = 0; red = 1", "    red = 2"].map(String::from);
        assert_eq!(python_bound_below("red", Some(&f), &assigns, &[true; 3], &imports), Some(2));
        let top = ["redder, red = (1, 2)", "blue = 3"].map(String::from);
        assert_eq!(python_bound_below("red", None, &top, &[true; 2], &imports), Some(-1));
        assert_eq!(python_bound_below("blue", None, &top, &[true; 2], &imports), Some(-1));
        let params_decoy = ["def f(redder: int):", "    pass"].map(String::from);
        assert_eq!(python_bound_below("red", Some(&f), &params_decoy, &[true; 2], &imports), None);
        let targets_decoy = ["def f():", "    for redder in xs: pass"].map(String::from);
        assert_eq!(python_bound_below("red", Some(&f), &targets_decoy, &[true; 2], &imports), None);
        let assigns_decoy = ["def f():", "    redder = 1"].map(String::from);
        assert_eq!(python_bound_below("red", Some(&f), &assigns_decoy, &[true; 2], &imports), None);
        let top_decoy = ["redder = 1".to_owned()];
        assert_eq!(python_bound_below("red", None, &top_decoy, &[true], &imports), None);
        let escaped = ["fooXbar = 1; foo.bar = 2".to_owned()];
        assert_eq!(python_bound_below("foo.bar", None, &escaped, &[true], &imports), None);
    }

    /// Fork name-matcher.ts:4854,4858-4864: a parameter in a multiline signature is bound everywhere.
    #[test]
    fn zit_python_bound_below_multiline_parameter() {
        let lines = ["def f(", "    red: str,", "):", "    red()"].map(String::from);
        let f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 1);
        assert_eq!(python_bound_below("red", Some(&f), &lines, &[true, false, false, true], &HashMap::new()), Some(-1));
    }

    /// Fork name-matcher.ts:567-589,4867-4872: an assignment is recorded at its body line, not an argument continuation.
    #[test]
    fn zit_python_bound_below_statement_start_assignment() {
        let lines = ["def f():", "    f(", "        through=value)", "    through = value"].map(String::from);
        let f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 1);
        assert_eq!(python_bound_below("through", Some(&f), &lines, &[true, true, false, true], &HashMap::new()), Some(3));
        assert_eq!(python_bound_below("through", Some(&f), &lines[..3], &[true, true, false], &HashMap::new()), None);
    }

    /// Fork name-matcher.ts:4853,4870: loop and as targets bind even on continuation lines.
    #[test]
    fn zit_python_bound_below_for_and_as_targets() {
        let f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 1);
        for text in ["    for red in values:", "    with context() as red:", "    except Error as red:"] {
            let lines = ["def f():".to_string(), text.to_string()];
            assert_eq!(python_bound_below("red", Some(&f), &lines, &[true, false], &HashMap::new()), Some(1), "{text}");
        }
    }

    /// Fork name-matcher.ts:4879-4883: a module tuple assignment overrides a later body binding.
    #[test]
    fn zit_python_bound_below_module_tuple_overrides_body() {
        let lines = ["red, green = (1, 2)", "def f():", "    red = 3"].map(String::from);
        let f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 2);
        assert_eq!(python_bound_below("red", Some(&f), &lines, &[true, true, true], &HashMap::new()), Some(-1));
    }
}

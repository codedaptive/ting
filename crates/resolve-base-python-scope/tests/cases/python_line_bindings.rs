use resolve_base_python_scope::{python_line_bindings, PythonBinding};

#[test]
fn zut_regex_once_opaque_names_use_ascii_boundaries_and_are_independent() {
    assert!(python_line_bindings(&["fooX := 1; foo".into()], 0, &[false], "foo").is_empty());
    assert!(python_line_bindings(&["as fooX; foo".into()], 0, &[false], "foo").is_empty());
    assert!(matches!(&python_line_bindings(&["éfoo := 1".into()], 0, &[false], "foo")[..], [PythonBinding::Other]));
    assert!(matches!(&python_line_bindings(&["as baré".into()], 0, &[false], "bar")[..], [PythonBinding::Other]));
    assert!(python_line_bindings(&["aab := 1; a+b".into()], 0, &[false], "a+b").is_empty());
}

#[test]
fn zut_regex_once_annotations_capture_each_name_and_type() {
    assert!(matches!(&python_line_bindings(&["alpha: pkg.First".into()], 0, &[true], "alpha")[..], [PythonBinding::Assign { r#type: Some(t), value, line: 0 }] if t == "pkg.First" && value == ""));
    assert!(matches!(&python_line_bindings(&["beta: Second = make()".into()], 0, &[true], "beta")[..], [PythonBinding::Assign { r#type: Some(t), value, line: 0 }] if t == "Second" && value == "make()"));
    assert!(python_line_bindings(&["alphaX: Wrong = alpha".into()], 0, &[true], "alpha").is_empty());
}

// Fork name-matcher.ts:642-655: imports encode module and imported names.
#[test]
fn zut_line_bindings_import_keys_and_star() {
    assert!(matches!(&python_line_bindings(&["from a import x".into()], 0, &[true], "x")[..], [PythonBinding::Import { key }] if key == "a:x"));
    assert!(matches!(&python_line_bindings(&["import a.b as x".into()], 0, &[true], "x")[..], [PythonBinding::Import { key }] if key == "a.b:*"));
    assert!(matches!(&python_line_bindings(&["from a import *".into()], 0, &[true], "x")[..], [PythonBinding::Other]));
}

// Fork name-matcher.ts:660-680: global and annotated assignment have distinct bindings.
#[test]
fn zut_line_bindings_global_and_annotation() {
    assert!(matches!(&python_line_bindings(&["global x".into()], 0, &[true], "x")[..], [PythonBinding::Global]));
    assert!(matches!(&python_line_bindings(&["x: T = C()".into()], 0, &[true], "x")[..], [PythonBinding::Assign { r#type: Some(t), value, line: 0 }] if t == "T" && value == "C()"));
}

// Fork name-matcher.ts:683-685: loop, as, lambda and walrus bindings are opaque.
#[test]
fn zut_line_bindings_other_binding_forms() {
    for text in ["for x in items:", "with lock as x:", "f = lambda x: x", "if (x := f()):"] {
        assert!(python_line_bindings(&[text.into()], 0, &[true], "x").iter().any(|b| matches!(b, PythonBinding::Other)), "{text}");
    }
}

// Fork name-matcher.ts:660-680: `nonlocal`, `del` and a `case` pattern bind the name opaquely.
#[test]
fn zut_line_bindings_nonlocal_del_case_are_other() {
    for text in ["nonlocal x", "del x", "case x:"] {
        assert!(matches!(&python_line_bindings(&[text.into()], 0, &[true], "x")[..], [PythonBinding::Other]), "{text}");
    }
}

// Fork name-matcher.ts:658-676: an attribute write binds nothing; a compound, chained or augmented target naming it
// is opaque.
#[test]
fn zut_line_bindings_attribute_and_compound_targets() {
    assert!(python_line_bindings(&["x.y = C()".into()], 0, &[true], "x").is_empty());
    for text in ["x, y = t", "y = x = C()", "x += 1"] {
        assert!(matches!(&python_line_bindings(&[text.into()], 0, &[true], "x")[..], [PythonBinding::Other]), "{text}");
    }
}

// Fork name-matcher.ts:639-640, :668: a statement is read across its continuation lines; a line that starts no
// statement cannot assign.
#[test]
fn zut_line_bindings_continuation_and_non_statement_lines() {
    let lines: Vec<String> = vec!["x = (".into(), "    C())".into()];
    let joined = python_line_bindings(&lines, 0, &[true, false], "x");
    assert!(matches!(&joined[..], [PythonBinding::Assign { r#type: None, value, line: 0 }] if value == "(\n    C())"));
    assert!(python_line_bindings(&["x = C()".into()], 0, &[false], "x").is_empty());
}

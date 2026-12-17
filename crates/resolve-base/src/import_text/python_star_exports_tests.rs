// codechi:test zut
//! Literal Python star exports.

use super::python_star_exports::python_star_exports;

#[test]
fn zut_python_all_commented_entry_counts_as_the_fork_reads_it() {
    let expected = ["shown".to_string(), "hidden".to_string()].into_iter().collect();
    assert_eq!(python_star_exports("__all__ = [\n    \"shown\",\n    # \"hidden\",\n]\n"), Some(expected));
}

#[test]
#[ignore = "fork-faithful, disputed: fork 4fdda779 import-resolver.ts:1199-1203 gives shown and hidden; correct answer"]
fn zut_correct_python_all_commented_entry_is_not_exported() {
    let expected = ["shown".to_string()].into_iter().collect();
    assert_eq!(python_star_exports("__all__ = [\n    \"shown\",\n    # \"hidden\",\n]\n"), Some(expected));
}

#[test]
fn zut_python_all_mixed_list_keeps_its_literals_as_the_fork_does() {
    let expected = ["shown".to_string()].into_iter().collect();
    assert_eq!(python_star_exports("__all__ = [\"shown\", dynamic_name]\n"), Some(expected));
}

#[test]
#[ignore = "fork-faithful, disputed: fork 4fdda779 import-resolver.ts:1199-1203 gives shown; correct answer"]
fn zut_correct_python_all_mixed_list_is_unknown() {
    assert_eq!(python_star_exports("__all__ = [\"shown\", dynamic_name]\n"), None);
}

#[test]
fn zut_python_all_every_assignment_adds_its_names() {
    // import-resolver.ts:1189-1203 unions assignments; Python keeps only the last.
    let expected = ["old".to_string(), "new".to_string()].into_iter().collect();
    assert_eq!(python_star_exports("__all__ = [\"old\"]\n__all__ = [\"new\"]\n"), Some(expected));
}

#[test]
fn zut_python_all_missing_is_unknown() {
    assert_eq!(python_star_exports("def shown(): pass\n"), None);
}

#[test]
fn zut_python_all_literal_list_returns_names() {
    let expected = ["shown".to_string(), "other".to_string()]
        .into_iter()
        .collect();
    assert_eq!(
        python_star_exports("__all__ = [\"shown\", 'other']\n"),
        Some(expected)
    );
}

#[test]
fn zut_python_all_literal_tuple_returns_names() {
    let expected = ["a".to_string()].into_iter().collect();
    assert_eq!(python_star_exports("__all__ = (\"a\",)\n"), Some(expected));
}

#[test]
fn zut_python_all_literal_append_adds_names() {
    let expected = ["a".to_string(), "b".to_string()].into_iter().collect();
    assert_eq!(
        python_star_exports("__all__ = [\"a\"]\n__all__ += [\"b\"]\n"),
        Some(expected)
    );
}

#[test]
fn zut_python_all_annotated_literal_returns_names() {
    let expected = ["a".to_string()].into_iter().collect();
    assert_eq!(
        python_star_exports("__all__: list[str] = [\"a\"]\n"),
        Some(expected)
    );
}

#[test]
fn zut_python_all_nonliteral_expression_is_unknown() {
    assert_eq!(python_star_exports("__all__ = base + [\"a\"]\n"), None);
}

#[test]
fn zut_python_all_extend_is_unknown() {
    assert_eq!(
        python_star_exports("__all__ = [\"b\"]\n__all__.extend([\"a\"])\n"),
        None
    );
}

#[test]
fn zut_python_all_empty_means_public_names() {
    assert_eq!(python_star_exports("__all__ = []\n"), None);
}

#[test]
fn zut_python_all_inside_docstring_is_ignored() {
    assert_eq!(
        python_star_exports("\"\"\"\n__all__ = [\"x\"]\n\"\"\"\n"),
        None
    );
}

#[test]
fn zut_python_all_trailing_expression_is_unknown() {
    assert_eq!(python_star_exports("__all__ = [\"a\"] + extra\n"), None);
}

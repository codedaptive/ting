//! Literal Python star exports.

use resolve_base_imports::python_star_exports;

#[test]
fn zut_python_all_commented_entry_counts_as_the_fork_reads_it() {
    let expected = ["shown".to_string(), "hidden".to_string()].into_iter().collect();
    assert_eq!(python_star_exports("__all__ = [\n    \"shown\",\n    # \"hidden\",\n]\n"), Some(expected));
}

#[test]
fn zut_python_all_mixed_list_keeps_its_literals_as_the_fork_does() {
    let expected = ["shown".to_string()].into_iter().collect();
    assert_eq!(python_star_exports("__all__ = [\"shown\", dynamic_name]\n"), Some(expected));
}

#[test]
fn literal_assignments_accumulate_including_tuples_annotations_and_appends() {
    let expected = ["a", "b", "c", "d"].map(String::from).into_iter().collect();
    let source = "__all__ = ['a']\n__all__ = ('b',)\n__all__: list[str] = ['c']\n__all__ += ['d']";
    assert_eq!(python_star_exports(source), Some(expected));
}

#[test]
fn an_unknown_or_empty_export_set_leaves_public_names_available() {
    for text in [
        "__all__ = base + ['a']",
        "__all__ = ['b']\n__all__.extend(['a'])",
        "__all__ = []",
        "\"\"\"\n__all__ = ['a']\n\"\"\"",
        "__all__ = ['a'] + extra",
        "__all__ = ['a'",
    ] {
        assert_eq!(python_star_exports(text), None, "{text}");
    }
}

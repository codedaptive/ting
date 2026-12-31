// codechi:test zit
use super::extract_python_re_exports::extract_python_re_exports;
use crate::types::ReExport;

#[test]
fn zut_python_barrel_preserves_statement_order_and_puts_star_before_names() {
    assert_eq!(
        extract_python_re_exports(
            "from .alpha import one, two as renamed\nfrom .beta import *\nfrom .gamma import first, *, last as end\n"
        ),
        vec![
            ReExport::Named { exported_name: "one".into(), original_name: "one".into(), source: ".alpha".into() },
            ReExport::Named { exported_name: "renamed".into(), original_name: "two".into(), source: ".alpha".into() },
            ReExport::Wildcard { source: ".beta".into() },
            ReExport::Wildcard { source: ".gamma".into() },
            ReExport::Named { exported_name: "first".into(), original_name: "first".into(), source: ".gamma".into() },
            ReExport::Named { exported_name: "end".into(), original_name: "last".into(), source: ".gamma".into() },
        ]
    );
}

#[test]
fn zut_comment_and_docstring_do_not_create_re_exports() {
    assert_eq!(
        extract_python_re_exports("# from .x import y\n\"\"\"\nfrom .x import y\n\"\"\"\n"),
        Vec::<ReExport>::new()
    );
}

#[test]
fn zut_plain_import_and_all_do_not_create_re_exports() {
    assert_eq!(
        extract_python_re_exports("import os as o\n__all__ = ['o']\n"),
        Vec::<ReExport>::new()
    );
}

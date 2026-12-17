// codechi:test zut
use super::python_from_imports::python_from_imports;

#[test]
fn zut_relative_source_with_several_names() {
    let got = python_from_imports("from ..pkg.impl import alpha, beta, gamma\n");
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].source, "..pkg.impl");
    assert_eq!(got[0].names, [("alpha".into(), "alpha".into()), ("beta".into(), "beta".into()), ("gamma".into(), "gamma".into())]);
    assert!(!got[0].star);
}

#[test]
fn zut_alias_preserves_original_and_local_name() {
    let got = python_from_imports("from pkg import original as renamed\n");
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].source, "pkg");
    assert_eq!(got[0].names, [("original".into(), "renamed".into())]);
    assert!(!got[0].star);
}

#[test]
fn zut_star_sets_the_star_flag() {
    let got = python_from_imports("from .pkg import *\n");
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].source, ".pkg");
    assert!(got[0].names.is_empty());
    assert!(got[0].star);
}

#[test]
fn zut_parenthesized_multiline_list() {
    let got = python_from_imports("from .pkg import (\n  first,\n  second as other,\n)\n");
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].source, ".pkg");
    assert_eq!(got[0].names, [("first".into(), "first".into()), ("second".into(), "other".into())]);
    assert!(!got[0].star);
}

#[test]
fn zut_backslash_continuations_join_the_list() {
    let got = python_from_imports("from .pkg import first, \\\n    second, \\\r\n    third\n");
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].source, ".pkg");
    assert_eq!(got[0].names, [("first".into(), "first".into()), ("second".into(), "second".into()), ("third".into(), "third".into())]);
    assert!(!got[0].star);
}

#[test]
fn zut_from_dot_has_dot_as_source() {
    let got = python_from_imports("from . import x\n");
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].source, ".");
    assert_eq!(got[0].names, [("x".into(), "x".into())]);
    assert!(!got[0].star);
}

#[test]
fn zut_dotted_item_is_dropped() {
    let got = python_from_imports("from pkg import a.b, valid\n");
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].source, "pkg");
    assert_eq!(got[0].names, [("valid".into(), "valid".into())]);
    assert!(!got[0].star);
}

#[test]
fn zut_empty_source_is_skipped() {
    assert!(python_from_imports("from  import x\n").is_empty());
}

#[test]
fn zut_semicolon_ends_the_list() {
    let got = python_from_imports("from pkg import x; from other import y\n");
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].source, "pkg");
    assert_eq!(got[0].names, [("x".into(), "x".into())]);
    assert!(!got[0].star);
}

#[test]
fn zut_indented_lines_are_in_source_order() {
    let got = python_from_imports("    from first import a\n\tfrom .second import b as c\n");
    assert_eq!(got.len(), 2);
    assert_eq!(got[0].source, "first");
    assert_eq!(got[0].names, [("a".into(), "a".into())]);
    assert!(!got[0].star);
    assert_eq!(got[1].source, ".second");
    assert_eq!(got[1].names, [("b".into(), "c".into())]);
    assert!(!got[1].star);
}

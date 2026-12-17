// codechi:test zut
//! Fork `name-matcher.ts:7694, 7887`: `package a.b` lines, a package object aside.

use super::scala_package_clauses::scala_package_clauses;

#[test]
fn reads_each_clause_in_order() {
    let source = "package sttp\npackage client4\n\nobject X\n";
    assert_eq!(scala_package_clauses(source), vec!["sttp", "client4"]);
}

#[test]
fn keeps_a_dotted_clause_whole() {
    assert_eq!(scala_package_clauses("  package sttp.client4  \n"), vec!["sttp.client4"]);
}

#[test]
fn a_package_object_or_a_braced_package_is_no_clause() {
    assert!(scala_package_clauses("package object client4 extends SttpApi\npackage foo {\n").is_empty());
}

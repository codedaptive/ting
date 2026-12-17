// codechi:test zit
//! `find_by_qualified_name`: wildcards, literal dots, kind order.

use crate::graph::queries::GraphQueryManager;
use crate::graph::test_support::graph_fixture;

fn names(pattern: &str) -> Vec<String> {
    let g = graph_fixture();
    GraphQueryManager::new(&g)
        .find_by_qualified_name(pattern)
        .into_iter()
        .map(|n| n.id)
        .collect()
}

#[test]
fn matches_wildcards_kind_by_kind() {
    // Classes before methods, whatever the file order; within a kind, file then line.
    assert_eq!(
        names("*Class*"),
        [
            "class:BaseClass",
            "class:DerivedClass",
            "method:BaseClass.constructor",
            "method:BaseClass.getValue",
            "method:DerivedClass.constructor",
            "method:DerivedClass.print",
            "method:DerivedClass.getName"
        ]
    );
    assert_eq!(names("?ainClass"), Vec::<String>::new());
    assert_eq!(names("main"), ["fn:main"]);
    assert_eq!(
        names("DerivedClass::get?ame"),
        ["method:DerivedClass.getName"]
    );
}

#[test]
fn every_other_character_is_literal() {
    assert!(names("Base.lass").is_empty());
    assert!(names("Printable(").is_empty());
}

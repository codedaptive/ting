// codechi:test rit
//! The classes of a name a call may mean.

use super::reachable_classes::reachable_classes;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn class(id: &str, file: &str, language: Language, qn: &str, start: u32, end: u32) -> Node {
    let mut n = node(id, NodeKind::Class, "Store", qn, file, language, start);
    n.end_line = end;
    n
}

#[test]
fn own_file_first_same_language_reachable_and_no_test_class_from_production() {
    let mut f = node(
        "f",
        NodeKind::Function,
        "run",
        "run",
        "Sources/B.swift",
        Language::Swift,
        1,
    );
    f.end_line = 9;
    let ctx = context_of(vec![
        class("a", "Sources/A.swift", Language::Swift, "Store", 1, 5),
        class("b", "Sources/B.swift", Language::Swift, "Store", 20, 25),
        class("k", "Sources/K.kt", Language::Kotlin, "Store", 1, 5),
        class(
            "t",
            "Tests/StoreTests.swift",
            Language::Swift,
            "Store",
            1,
            5,
        ),
        f,
        class("n", "Sources/B.swift", Language::Swift, "run::Store", 2, 4),
    ]);
    let ids = |file: &str, line: u32| -> Vec<String> {
        let r = uref(
            "c",
            "Store.save",
            EdgeKind::Calls.into(),
            file,
            Language::Swift,
            line,
        );
        reachable_classes("Store", &r, &ctx)
            .into_iter()
            .map(|n| n.id)
            .collect()
    };
    assert_eq!(ids("Sources/B.swift", 30), ["b", "a"]);
    assert_eq!(ids("Sources/B.swift", 3), ["b", "n", "a"]);
    assert_eq!(ids("Tests/UseTests.swift", 3), ["a", "b", "t"]);
}

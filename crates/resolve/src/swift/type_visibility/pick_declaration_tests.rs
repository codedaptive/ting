// codechi:test rit
use super::pick_declaration::pick_declaration;
use super::scored::Scored;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

fn scored(id: &str, file: &str, depth: usize, lines: u32) -> Scored {
    let mut n = node(id, NodeKind::Struct, "T", "T", file, Language::Swift, 1);
    n.end_line = 1 + lines;
    Scored { node: n, depth }
}

fn site(file: &str) -> UnresolvedRef {
    uref(
        "f",
        "T",
        EdgeKind::References.into(),
        file,
        Language::Swift,
        1,
    )
}

fn picked(list: &[Scored], file: &str) -> Option<String> {
    pick_declaration(list, &site(file)).map(|n| n.id)
}

#[test]
fn the_innermost_scope_wins_then_the_same_file_then_the_nearest_directory() {
    let inner = [
        scored("a", "x/A.swift", 0, 5),
        scored("b", "y/B.swift", 2, 5),
    ];
    assert_eq!(picked(&inner, "z/C.swift").as_deref(), Some("b"));
    let same = [
        scored("a", "x/A.swift", 0, 5),
        scored("b", "y/B.swift", 0, 5),
    ];
    assert_eq!(picked(&same, "y/B.swift").as_deref(), Some("b"));
    let near = [
        scored("a", "x/A.swift", 0, 5),
        scored("b", "y/B.swift", 0, 5),
    ];
    assert_eq!(picked(&near, "y/z/C.swift").as_deref(), Some("b"));
}

#[test]
fn a_tie_is_none_and_one_files_twins_count_once() {
    let tie = [
        scored("a", "x/A.swift", 0, 5),
        scored("b", "y/B.swift", 0, 5),
    ];
    assert_eq!(picked(&tie, "z/C.swift"), None);
    let twins = [
        scored("short", "x/A.swift", 0, 0),
        scored("long", "x/A.swift", 0, 9),
    ];
    assert_eq!(picked(&twins, "z/C.swift").as_deref(), Some("long"));
    assert_eq!(picked(&[], "z/C.swift"), None);
}

// codechi:test rit
use super::paren_list_after::paren_list_after;
use ::resolve_base::context::MemoryContext;

fn ctx() -> MemoryContext {
    let mut c = MemoryContext::default();
    c.add_file(
        "A.swift",
        "let a = 1\nlet x = Kit.make(on: f(1),\n    limit: 2)\nfunc make<T>(on db: Int) {}\n",
    );
    c
}

#[test]
fn zut_contract_utf16_column_selects_the_later_argument_list() {
    let mut c = MemoryContext::default();
    c.add_file("A.swift", "let s = \"漢漢漢漢漢漢漢漢\"; a.sorted(wrong); xs.sorted(limit: 1)");
    assert_eq!(paren_list_after("A.swift", 1, 37, "sorted", &c).as_deref(), Some("limit: 1"));
}

#[test]
fn zut_reads_a_balanced_list_across_lines() {
    let c = ctx();
    assert_eq!(
        paren_list_after("A.swift", 2, 0, "make", &c).as_deref(),
        Some("on: f(1),\n    limit: 2")
    );
}

#[test]
fn zut_a_generic_list_may_sit_between_and_the_column_is_honoured() {
    let c = ctx();
    assert_eq!(
        paren_list_after("A.swift", 4, 0, "make", &c).as_deref(),
        Some("on db: Int")
    );
    assert_eq!(
        paren_list_after("A.swift", 2, 40, "make", &c).as_deref(),
        Some("on db: Int")
    );
}

#[test]
fn zut_regex_once_names_are_escaped_and_have_ascii_left_boundaries() {
    let mut c = MemoryContext::default();
    c.add_file("A.swift", "_make(wrong); émake(right); makeX(no)\naXb(wrong); a.b(exact)\nother(second)");
    assert_eq!(paren_list_after("A.swift", 1, 0, "make", &c).as_deref(), Some("right"));
    assert_eq!(paren_list_after("A.swift", 2, 0, "a.b", &c).as_deref(), Some("exact"));
    assert_eq!(paren_list_after("A.swift", 3, 0, "other", &c).as_deref(), Some("second"));
}

#[test]
fn zut_javascript_whitespace_in_paren_list_gaps() {
    let cases = [
        ("name FEFF", "xs.sorted\u{FEFF}(limit: 1)", "sorted", Some("limit: 1")),
        ("name 0085", "xs.sorted\u{85}(limit: 1)", "sorted", None),
        ("generic FEFF", "func make<T>\u{FEFF}(on db: Int)", "make", Some("on db: Int")),
        ("generic 0085", "func make<T>\u{85}(on db: Int)", "make", None),
    ];
    let mut results = Vec::new();
    for (label, text, name, expected) in cases {
        let mut c = MemoryContext::default();
        c.add_file("A.swift", text);
        results.push((label, paren_list_after("A.swift", 1, 0, name, &c), expected));
    }
    assert!(
        results.iter().all(|(_, actual, expected)| actual.as_deref() == *expected),
        "case results (label, actual, expected): {results:#?}"
    );
}

#[test]
fn zut_no_file_or_no_list_is_none() {
    let c = ctx();
    assert_eq!(paren_list_after("B.swift", 1, 0, "make", &c), None);
    assert_eq!(paren_list_after("A.swift", 1, 0, "nothing", &c), None);
}

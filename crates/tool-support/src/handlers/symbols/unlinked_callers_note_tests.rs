// codechi:test zut
use crate::handlers::symbols::unlinked_callers_note;

#[test]
fn zut_unlinked_callers_note_empty_for_no_sites() {
    assert_eq!(unlinked_callers_note("is_match", &[]), "");
}

#[test]
fn zut_unlinked_callers_note_singular_for_one_site() {
    assert_eq!(
        unlinked_callers_note("is_match", &[("src/lib.rs".into(), 17)]),
        "> 1 reference named \"is_match\" was not linked to any definition; it may be a caller:\n> - src/lib.rs:17"
    );
}

#[test]
fn zut_unlinked_callers_note_five_sites_have_no_more_line() {
    let sites = [
        ("z.rs".into(), 9),
        ("a.rs".into(), 2),
        ("m.rs".into(), 4),
        ("b.rs".into(), 8),
        ("c.rs".into(), 1),
    ];
    assert_eq!(
        unlinked_callers_note("is_match", &sites),
        "> 5 references named \"is_match\" were not linked to any definition; callers may be among them:\n> - z.rs:9\n> - a.rs:2\n> - m.rs:4\n> - b.rs:8\n> - c.rs:1"
    );
}

#[test]
fn zut_unlinked_callers_note_seven_sites_preserve_order_and_count_the_rest() {
    let sites = [
        ("z.rs".into(), 9),
        ("a.rs".into(), 2),
        ("m.rs".into(), 4),
        ("b.rs".into(), 8),
        ("c.rs".into(), 1),
        ("d.rs".into(), 6),
        ("e.rs".into(), 7),
    ];
    assert_eq!(
        unlinked_callers_note("is_match", &sites),
        "> 7 references named \"is_match\" were not linked to any definition; callers may be among them:\n> - z.rs:9\n> - a.rs:2\n> - m.rs:4\n> - b.rs:8\n> - c.rs:1\n> - … +2 more"
    );
}

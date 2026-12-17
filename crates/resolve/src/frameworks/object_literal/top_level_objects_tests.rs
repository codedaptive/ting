// codechi:test zut
use super::top_level_objects;

// Fork object-literal.ts:58-75; offsets are bytes in the Rust port.
#[test]
fn zut_object_range_ends_at_its_closing_brace_offset() {
    let source = "é {a:{b:1}}, {x:'}'}";
    assert_eq!(top_level_objects(source, 0, source.len()), vec![3..11, 14..20]);
}

#[test]
fn zut_fork_skips_quotes_but_not_enclosing_arrays_or_parentheses() {
    let source = "'{}' [{}] ({}) {}";
    assert_eq!(top_level_objects(source, 0, source.len()), vec![6..7, 11..12, 15..16]);
}

#[test]
fn zut_search_is_bounded_by_the_requested_range() {
    let source = "{} {} {}";
    assert_eq!(top_level_objects(source, 3, 5), vec![3..4]);
}

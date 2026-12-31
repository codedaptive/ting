// codechi:test zut
use super::join_kotlin_split_constructors;

fn run(source: &str) -> Vec<u16> {
    join_kotlin_split_constructors(&source.encode_utf16().collect::<Vec<_>>())
}

#[test]
fn blanks_split_primary_constructor_with_modifier() {
    assert_eq!(run("class X\n  internal constructor(x: Int) : Base"), "class X\n                      (x: Int) : Base".encode_utf16().collect::<Vec<_>>());
}

#[test]
fn leaves_same_line_and_non_class_constructors() {
    for source in ["class X constructor()", "object X\nconstructor()", "class X\nconstructorName()"] {
        assert_eq!(run(source), source.encode_utf16().collect::<Vec<_>>());
    }
}

#[test]
fn leaves_source_without_constructor() {
    assert_eq!(run("class X\n  fun f() {}"), "class X\n  fun f() {}".encode_utf16().collect::<Vec<_>>());
}

#[test]
fn keeps_utf16_offsets_after_supplementary_character() {
    let out = run("😀\nclass X\nconstructor()");
    assert_eq!(out, "😀\nclass X\n           ()".encode_utf16().collect::<Vec<_>>());
    assert_eq!(out.len(), 24);
}

#[test]
fn matches_the_fork_on_generics_comments_annotations_and_crlf() {
    // Expected output from the fork's compiled `joinKotlinSplitConstructors` (4fdda779) on the same input.
    let source = "class Foo<T : Comparable<T>>\n// c\n  @Ann(x) private constructor (a: Int)\nclass B\r\nconstructor()";
    let expected = "class Foo<T : Comparable<T>>\n// c\n                              (a: Int)\nclass B\r\n           ()";
    assert_eq!(run(source), expected.encode_utf16().collect::<Vec<_>>());
}

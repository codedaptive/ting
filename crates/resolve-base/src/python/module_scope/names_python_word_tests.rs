// codechi:test zut
use super::names_python_word;

// Fork name-matcher.ts:658, `(?<![\w.])`: a name after a word character or `.` is part of something else.
#[test]
fn zut_word_refuses_attribute_and_longer_name() {
    assert!(!names_python_word("obj.conn = 1", "conn"));
    assert!(!names_python_word("myconn = 1", "conn"));
    assert!(names_python_word("conn = 1", "conn"));
    assert!(names_python_word("(conn, x) = t", "conn"));
}

// Fork name-matcher.ts:658, `\b`: the name must end where the word ends.
#[test]
fn zut_word_needs_a_boundary_after() {
    assert!(!names_python_word("connection = 1", "conn"));
    assert!(names_python_word("conn=1", "conn"));
    assert!(names_python_word("x, conn", "conn"));
}

// Fork name-matcher.ts:658, `(?!\s*[.\[])`: a name followed by `.` or `[` (spaces between too) is read, not bound.
#[test]
fn zut_word_refuses_attribute_and_subscript_use() {
    assert!(!names_python_word("conn.x = 1", "conn"));
    assert!(!names_python_word("conn [0] = 1", "conn"));
    assert!(!names_python_word("conn  .x = 1", "conn"));
}

// Fork name-matcher.ts:658 tries every place: a refused first spelling does not hide a later one.
#[test]
fn zut_word_found_after_a_refused_spelling() {
    assert!(names_python_word("conn.close(); conn = 2", "conn"));
}

// JavaScript's `\w` is ASCII: a non-ASCII letter before the name is no word character.
#[test]
fn zut_word_word_characters_are_ascii() {
    assert!(names_python_word("éconn = 1", "conn"));
}

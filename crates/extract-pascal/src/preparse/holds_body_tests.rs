// codechi:test zut
use super::holds_body::holds_body;

fn body(s: &str) -> bool {
    let units: Vec<u16> = s.encode_utf16().collect();
    holds_body(&units, 0, units.len())
}

#[test]
fn locals_and_a_closed_body_are_a_body() {
    assert!(body(" var I: Integer; begin Foo(I); end; "));
    assert!(body(" asm mov eax, 1 end; "));
}

#[test]
fn locals_alone_or_a_body_without_its_semicolon_are_not() {
    assert!(!body("\nvar\n  Code: Byte;\n"));
    assert!(!body(" begin X; end "));
    assert!(!body(" inline; "));
}

#[test]
fn a_nested_routine_owns_its_own_body() {
    assert!(!body(" procedure L; begin end; "));
    assert!(body(" procedure L; begin end; begin L; end; "));
    assert!(body(" procedure F; forward; begin end; "));
}

#[test]
fn closing_an_unopened_block_counts_as_a_body() {
    assert!(body(" end; "));
}

#[test]
fn blocks_inside_the_body_must_close() {
    assert!(body(" begin try X; finally Y; end; case A of 1: ; end; end; "));
    assert!(!body(" begin try X; end; "));
    // A `case` inside a record is its variant part and opens no block.
    assert!(body(" type R = record case B: Byte of 0: (X: Byte); end; begin end; "));
}

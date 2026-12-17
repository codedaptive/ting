// codechi:test zut
//! Fork `name-matcher.ts:7753-7780`: the receiver's dotted identifiers, call and type arguments dropped.

use super::scala_receiver_name::scala_receiver_name;

#[test]
fn drops_call_arguments() {
    assert_eq!(scala_receiver_name("  proc(\"bash\")."), "proc");
}

#[test]
fn drops_type_arguments() {
    assert_eq!(scala_receiver_name("Alternative[List]."), "Alternative");
}

#[test]
fn keeps_a_dotted_path() {
    assert_eq!(scala_receiver_name("val x = checker.value. "), "checker.value");
}

#[test]
fn drops_type_then_call_arguments() {
    assert_eq!(scala_receiver_name("  opt[Int](\"n\")."), "opt");
}

#[test]
fn drops_nested_call_arguments() {
    assert_eq!(scala_receiver_name("fa.map(g(h(x)))."), "fa.map");
}

#[test]
fn empty_for_an_unbalanced_bracket() {
    assert_eq!(scala_receiver_name("x)."), "");
}

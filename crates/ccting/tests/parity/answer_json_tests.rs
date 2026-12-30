// codechi:test zut
//! The JSON in an answer: stdout only, `<N>` read as 0.
use crate::answer_json::answer_json;

#[test]
fn the_stdout_part_is_parsed_and_the_trailer_left_out() {
    let v = answer_json("{\"a\": 1}\n--- stderr ---\nwarn\n--- exit 0 ---\n").unwrap();
    assert_eq!(v["a"], 1);
}

#[test]
fn a_normalised_number_reads_as_zero() {
    let v = answer_json("{\"nodeCount\":5,\"dbSizeBytes\":<N>}\n--- exit 0 ---\n").unwrap();
    assert_eq!(v["nodeCount"], 5);
    assert_eq!(v["dbSizeBytes"], 0);
}

#[test]
fn a_text_answer_holds_no_json() {
    assert!(answer_json("Callers of \"run\" (2):\n--- exit 0 ---\n").is_none());
}

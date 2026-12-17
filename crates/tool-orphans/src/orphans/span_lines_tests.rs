// codechi:test zut
use super::span_lines::span_lines;

#[test]
fn reads_the_start_and_end_of_a_blast_span() {
    assert_eq!(span_lines("L3-L17"), (3, 17));
}

#[test]
fn any_other_text_is_zero() {
    for span in ["", "3-17", "L3", "L+3-L17", "L3-17", "Lx-L2"] {
        assert_eq!(span_lines(span), (0, 0), "{span:?}");
    }
}

// codechi:test rit
use ::tool_support::text::number_source_lines;

#[test]
fn each_line_gets_its_number_and_a_tab() {
    assert_eq!(
        number_source_lines("fn a() {\n}", 31),
        "31\tfn a() {\n32\t}"
    );
    assert_eq!(number_source_lines("x\n", 1), "1\tx\n2\t");
}

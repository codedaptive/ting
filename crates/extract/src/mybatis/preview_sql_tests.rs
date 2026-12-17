// codechi:test zut
use super::preview_sql;

fn preview(body: &str) -> String {
    preview_sql(&body.encode_utf16().collect::<Vec<u16>>())
}

#[test]
fn tags_and_whitespace_runs_become_single_spaces_then_trimmed() {
    assert_eq!(preview("\n    SELECT <include refid=\"userCols\"/> FROM users WHERE id = #{id}\n  "), "SELECT FROM users WHERE id = #{id}");
    assert_eq!(preview("  SELECT\t\u{a0} 1  \n"), "SELECT 1", "U+00A0 is JavaScript whitespace");
    assert_eq!(preview(""), "");
    assert_eq!(preview("<include refid=\"c\"/>"), "");
}

#[test]
fn a_tag_runs_to_its_first_bracket() {
    // The fork's output for a CDATA body: the `<![CDATA[ … <!-- x -->` run is one tag.
    assert_eq!(preview("<![CDATA[ SELECT * FROM t WHERE a < 1 <!-- x --> ]]>"), "]]>");
}

#[test]
fn keeps_the_first_200_utf16_units() {
    let body = "col_\u{e9}, ".repeat(40);
    let out = preview(&body);
    assert_eq!(out.encode_utf16().count(), 200);
    assert!(out.ends_with("col_"));
}

#[test]
fn a_cut_through_a_surrogate_pair_leaves_a_replacement_character() {
    let body = format!("{}\u{1F600}", "a".repeat(199));
    assert_eq!(preview(&body), format!("{}\u{FFFD}", "a".repeat(199)));
}

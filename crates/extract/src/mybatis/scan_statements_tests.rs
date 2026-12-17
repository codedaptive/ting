// codechi:test rit
use ::source_files::js::js_view;
use super::{find_mapper_root, scan_statements, Statement};

/// The statements of `text` with their verb, element, attribute and body texts.
fn scan(text: &str) -> Vec<(String, String, String, String)> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let view = js_view(&units);
    let root = find_mapper_root(&units, &view).unwrap();
    let s = |r: std::ops::Range<usize>| String::from_utf16_lossy(&units[r]);
    scan_statements(&view, &root)
        .into_iter()
        .map(|Statement { verb, span, attrs, body }| (verb, s(span), s(attrs), s(body)))
        .collect()
}

fn verbs(text: &str) -> Vec<String> {
    scan(text).into_iter().map(|(verb, ..)| verb).collect()
}

#[test]
fn pairs_each_opening_tag_with_its_first_closing_tag() {
    let found = scan("<mapper namespace=\"n\"><select id=\"a\">S <if x>1</if></select><sql id=\"c\">c</sql></mapper>");
    assert_eq!(
        found,
        vec![
            ("select".into(), "<select id=\"a\">S <if x>1</if></select>".into(), " id=\"a\"".into(), "S <if x>1</if>".into()),
            ("sql".into(), "<sql id=\"c\">c</sql>".into(), " id=\"c\"".into(), "c".into()),
        ]
    );
}

#[test]
fn a_closing_tag_may_have_spaces_before_its_bracket() {
    let found = scan("<mapper namespace=\"n\"><select id=\"a\">1</select ><select id=\"b\">2</select\n></mapper>");
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].1, "<select id=\"a\">1</select >");
    assert_eq!(found[1].1, "<select id=\"b\">2</select\n>");
}

#[test]
fn an_unclosed_element_is_passed_over() {
    // The fork's regex gives `b` only: `a` and `noclose` have no closing tag inside the body.
    let found = scan("<mapper namespace=\"a.B\"><select id=\"a\">SELECT 1 <update id=\"b\">U</update><sql id=\"noclose\">x</mapper>");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1, "<update id=\"b\">U</update>");
}

#[test]
fn a_closing_tag_after_the_root_does_not_count() {
    assert!(scan("<mapper namespace=\"n\"><select id=\"a\">1</mapper></select>").is_empty());
}

#[test]
fn a_self_closed_statement_runs_to_the_next_closing_tag() {
    let found = scan("<mapper namespace=\"a.B\">\n<select id=\"s\"/>\n<select id=\"t\">T</select>\n</mapper>\n");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].2, " id=\"s\"/");
    assert_eq!(found[0].3, "\n<select id=\"t\">T");
}

#[test]
fn the_ibatis_verbs_count_only_in_a_sql_map() {
    let body = "<statement id=\"r\">1</statement><procedure id=\"p\">2</procedure><select id=\"s\">3</select>";
    assert_eq!(verbs(&format!("<sqlMap>{body}</sqlMap>")), ["statement", "procedure", "select"]);
    assert_eq!(verbs(&format!("<mapper namespace=\"n\">{body}</mapper>")), ["select"]);
}

#[test]
fn a_verb_must_end_at_a_word_boundary() {
    assert_eq!(verbs("<mapper namespace=\"n\"><selection>1</selection><sqlx>2</sqlx><sql-x>3</sql-x></mapper>"), Vec::<String>::new());
}

#[test]
fn offsets_are_utf16_units_of_the_whole_text() {
    let text = "<mapper namespace=\"\u{1F600}\"><sql id=\"c\">\u{e9}</sql></mapper>";
    let units: Vec<u16> = text.encode_utf16().collect();
    let view = js_view(&units);
    let stmts = scan_statements(&view, &find_mapper_root(&units, &view).unwrap());
    assert_eq!(stmts[0].span, 23..42);
    assert_eq!(stmts[0].body, 35..36);
}

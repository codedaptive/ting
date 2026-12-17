// codechi:test rit
use ::source_files::js::js_view;
use ::source_files::js::line_starts;
use super::{find_mapper_root, scan_statements, statement_node};
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn first_node(path: &str, text: &str, id: &str) -> Node {
    let units: Vec<u16> = text.encode_utf16().collect();
    let view = js_view(&units);
    let root = find_mapper_root(&units, &view).unwrap();
    let stmt = &scan_statements(&view, &root)[0];
    statement_node(path, &units, &root.namespace, id, stmt, &line_starts(&view), 9)
}

#[test]
fn the_fork_s_node_for_a_statement() {
    // Expected values from the fork's MyBatisExtractor at f2b04c92 on the same text (`noid.xml` there).
    let text = "<mapper namespace=\"a.B\"><select>no id</select><delete id=\"d\" parameterType=\"P\" resultType=\"R\" databaseId=\"pg\">DELETE</delete></mapper>";
    let units: Vec<u16> = text.encode_utf16().collect();
    let view = js_view(&units);
    let root = find_mapper_root(&units, &view).unwrap();
    let stmt = &scan_statements(&view, &root)[1];
    let n = statement_node("noid.xml", &units, &root.namespace, "d", stmt, &line_starts(&view), 9);
    assert_eq!(n.id, "method:113559bbb2304277e39f7d30314b2bb9");
    assert_eq!((n.kind, n.language), (NodeKind::Method, Language::Xml));
    assert_eq!((n.name.as_str(), n.qualified_name.as_str()), ("d", "a.B::d"));
    assert_eq!(n.signature.as_deref(), Some("DELETE param=P result=R databaseId=pg"));
    assert_eq!(n.docstring.as_deref(), Some("DELETE"));
    assert_eq!((n.start_line, n.end_line, n.start_column, n.end_column, n.updated_at), (1, 1, 0, 0, 9));
}

#[test]
fn lines_run_from_the_element_to_just_past_it_and_the_docstring_may_be_empty() {
    let n = first_node("a.xml", "<mapper namespace=\"n\">\n\n<select id=\"s\">\n</select>\n</mapper>", "s");
    assert_eq!((n.start_line, n.end_line), (3, 4));
    assert_eq!(n.docstring.as_deref(), Some(""));
}

#[test]
fn the_id_hashes_the_utf16_offset_not_the_line() {
    // The fork's id for this text (`utf16.xml` there): the statement starts at unit 39 (the
    // emoji before it is two units).
    let text = "<mapper namespace=\"a.B\">\n<!-- \u{fc}\u{1F600} -->\r\n<select id=\"x\">SELECT \u{1F600} <include refid=\"c\"/></select></mapper>";
    let stripped = super::strip_xml_comments(&text.encode_utf16().collect::<Vec<u16>>());
    let n = first_node("utf16.xml", &String::from_utf16_lossy(&stripped), "x");
    assert_eq!(n.id, "method:ac2da531cd97c6daeef01448d9daf97d");
    assert_eq!(n.id, ::kernel::ids::node_id("utf16.xml", "method", "a.B::x", 39));
}

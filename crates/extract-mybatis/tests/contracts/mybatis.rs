//! The fork's `__tests__/mybatis-extractor-robustness.test.ts` (f2b04c92), case for case, and whole results compared
//! with the fork's own output on the same text.

use extract_mybatis::extract_mybatis;
use ::shared_model::ExtractionResult;
use ::shared_model::NodeKind;

fn methods(xml: &str, file: &str) -> Vec<::shared_model::Node> {
    extract_mybatis(file, xml).nodes.into_iter().filter(|n| n.kind == NodeKind::Method).collect()
}

fn qnames(xml: &str) -> Vec<String> {
    methods(xml, "FooMapper.xml").into_iter().map(|n| n.qualified_name).collect()
}

fn refs(xml: &str, file: &str) -> Vec<String> {
    extract_mybatis(file, xml).unresolved_references.into_iter().map(|r| r.reference_name).collect()
}

#[test]
fn attribute_quoting() {
    let ns = "com.example.FooMapper";
    assert_eq!(qnames(&format!("<mapper namespace='{ns}'><select id=\"getById\">SELECT 1</select></mapper>")), [format!("{ns}::getById")]);
    assert_eq!(qnames(&format!("<mapper namespace=\"{ns}\"><select id='getById'>SELECT 1</select></mapper>")), [format!("{ns}::getById")]);
    let xml = format!("<mapper namespace=\"{ns}\"><sql id=\"cols\">id, name</sql><select id='getById'>SELECT <include refid='cols'/> FROM t</select></mapper>");
    assert!(refs(&xml, "FooMapper.xml").contains(&format!("{ns}::cols")));
    let xml = format!("<mapper namespace='{ns}'><select id='getById' resultType='User' parameterType='int'>SELECT 1</select></mapper>");
    let sig = methods(&xml, "FooMapper.xml")[0].signature.clone().unwrap_or_default();
    assert!(sig.contains("result=User") && sig.contains("param=int"), "{sig}");
    let xml = format!("<mapper namespace='{ns}'><select id='getById' resultType='User'>SELECT 1</select><update id=\"touch\" parameterType=\"User\">UPDATE t SET x=1</update></mapper>");
    assert_eq!(qnames(&xml), [format!("{ns}::getById"), format!("{ns}::touch")]);
}

#[test]
fn xml_comments() {
    let names = |xml: &str| -> Vec<String> { methods(xml, "FooMapper.xml").into_iter().map(|n| n.name).collect() };
    let n = names("<mapper namespace=\"com.example.FooMapper\"><!-- <select id=\"dead\">SELECT 1</select> --><select id=\"live\">SELECT 2</select></mapper>");
    assert_eq!(n, ["live"]);
    let xml = "<mapper namespace=\"com.example.FooMapper\"><select id=\"getById\">SELECT 1 <!-- <include refid=\"cols\"/> --></select></mapper>";
    assert!(refs(xml, "FooMapper.xml").is_empty());
    let xml = "<mapper namespace=\"com.example.FooMapper\">\n<!--\n  a commented-out block\n  spanning several lines\n-->\n<select id=\"getById\">SELECT 1</select>\n</mapper>\n";
    assert_eq!(methods(xml, "FooMapper.xml")[0].start_line, 6);
    let n = names("<mapper namespace=\"com.example.FooMapper\"><![CDATA[<!--]]><select id=\"live\">SELECT 1</select><![CDATA[-->]]></mapper>");
    assert_eq!(n, ["live"]);
    let n = names("<mapper namespace=\"com.example.FooMapper\"><select id=\"before\">SELECT 1</select><!-- unterminated, swallowing a <select id=\"after\">SELECT 2</select>");
    assert_eq!(n, ["before"]);
}

#[test]
fn a_same_line_vendor_split_pair_keeps_two_ids() {
    let xml = "<mapper namespace=\"com.example.FooMapper\"><select id=\"findUser\" databaseId=\"oracle\">SELECT 1 FROM dual</select><select id=\"findUser\" databaseId=\"mysql\">SELECT 1</select></mapper>";
    let nodes = methods(xml, "FooMapper.xml");
    assert_eq!(nodes.len(), 2);
    assert_ne!(nodes[0].id, nodes[1].id);
    assert!(nodes.iter().all(|n| n.qualified_name == "com.example.FooMapper::findUser"));
    let mut sigs: Vec<String> = nodes.into_iter().filter_map(|n| n.signature).collect();
    sigs.sort();
    assert_eq!(sigs, ["SELECT databaseId=mysql", "SELECT databaseId=oracle"]);
}

#[test]
fn ibatis_sql_maps() {
    let q = |xml: &str| -> Vec<String> { methods(xml, "Account.xml").into_iter().map(|n| n.qualified_name).collect() };
    let xml = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE sqlMap PUBLIC \"-//iBATIS.com//DTD SQL Map 2.0//EN\" \"http://ibatis.apache.org/dtd/sql-map-2.dtd\">\n<sqlMap namespace=\"Account\">\n  <select id=\"getById\" resultClass=\"Account\">SELECT * FROM account WHERE id = #id#</select>\n  <insert id=\"insert\" parameterClass=\"Account\">INSERT INTO account (id) VALUES (#id#)</insert>\n</sqlMap>\n";
    assert_eq!(q(xml), ["Account::getById", "Account::insert"]);
    let node = &methods("<sqlMap>\n  <select id=\"Account.getById\" resultClass=\"Account\">SELECT 1</select>\n</sqlMap>\n", "Account.xml")[0];
    assert_eq!((node.name.as_str(), node.qualified_name.as_str()), ("getById", "Account::getById"));
    let xml = "<sqlMap namespace=\"Account\"><statement id=\"runIt\">SELECT 1</statement><procedure id=\"callIt\">{ call do_it() }</procedure></sqlMap>";
    assert_eq!(q(xml), ["Account::runIt", "Account::callIt"]);
    let xml = "<sqlMap namespace=\"Account\"><sql id=\"cols\">id, name</sql><select id=\"getById\">SELECT <include refid=\"cols\"/> FROM account</select></sqlMap>";
    assert_eq!(refs(xml, "Account.xml"), ["Account::cols"]);
    assert!(q("<sqlMapConfig><sqlMap resource=\"com/example/Account.xml\"/></sqlMapConfig>").is_empty());
}

#[test]
fn whitespace_in_close_tags() {
    let ns = "com.example.FooMapper";
    let xml = format!("<mapper namespace=\"{ns}\"><select id=\"a\">SELECT 1</select ><select id=\"b\">SELECT 2</select></mapper>");
    assert_eq!(qnames(&xml), [format!("{ns}::a"), format!("{ns}::b")]);
    let xml = format!("<mapper namespace=\"{ns}\"><sql id=\"cols\">id</sql><select id=\"a\">SELECT <include refid=\"cols\"/> FROM t</select ></mapper>");
    assert_eq!(refs(&xml, "FooMapper.xml"), [format!("{ns}::cols")]);
}

#[test]
fn qualified_include_refids() {
    let xml = "<mapper namespace=\"com.example.M\"><sql id=\"base\">id, name</sql><select id=\"getAll\">SELECT <include refid=\"com.example.M.base\"/> FROM t</select></mapper>";
    let result = extract_mybatis("M.xml", xml);
    assert!(result.nodes.iter().any(|n| n.qualified_name == "com.example.M::base"));
    assert_eq!(refs(xml, "M.xml"), ["com.example.M::base"]);
    let xml = "<mapper namespace=\"com.example.M\"><sql id=\"base\">id</sql><select id=\"getAll\">SELECT <include refid=\"base\"/> FROM t</select></mapper>";
    assert_eq!(refs(xml, "M.xml"), ["com.example.M::base"]);
}

/// The result as JSON without the timestamps, for comparison with the fork's output.
fn json(result: &ExtractionResult) -> serde_json::Value {
    let to = |v: Result<serde_json::Value, serde_json::Error>| v.unwrap_or_default();
    let mut v = serde_json::json!({
        "nodes": to(serde_json::to_value(&result.nodes)),
        "edges": to(serde_json::to_value(&result.edges)),
        "unresolvedReferences": to(serde_json::to_value(&result.unresolved_references)),
        "errors": to(serde_json::to_value(&result.errors)),
    });
    for node in v["nodes"].as_array_mut().into_iter().flatten() {
        node.as_object_mut().map(|m| m.remove("updatedAt"));
    }
    v
}

#[test]
fn the_whole_result_is_the_fork_s() {
    // The fork's MyBatisExtractor output at f2b04c92 for this text and path, `updatedAt` and `durationMs` left out.
    let xml = "<mapper namespace=\"a.B\">\n<!-- \u{fc}\u{1F600} -->\r\n<select id=\"x\">SELECT \u{1F600} <include refid=\"c\"/></select></mapper>";
    let want = r#"{"nodes":[{"id":"file:67f3583c51bedf2b8fe6b4b39efcc361","kind":"file","name":"utf16.xml","qualifiedName":"utf16.xml","filePath":"utf16.xml","language":"xml","startLine":1,"endLine":3,"startColumn":0,"endColumn":63},{"id":"method:ac2da531cd97c6daeef01448d9daf97d","kind":"method","name":"x","qualifiedName":"a.B::x","filePath":"utf16.xml","language":"xml","signature":"SELECT","startLine":3,"endLine":3,"startColumn":0,"endColumn":0,"docstring":"SELECT 😀"}],"edges":[{"source":"file:67f3583c51bedf2b8fe6b4b39efcc361","target":"method:ac2da531cd97c6daeef01448d9daf97d","kind":"contains"}],"unresolvedReferences":[{"fromNodeId":"method:ac2da531cd97c6daeef01448d9daf97d","referenceName":"a.B::c","referenceKind":"references","line":3,"column":0}],"errors":[]}"#;
    let want: serde_json::Value = serde_json::from_str(want).unwrap_or_default();
    assert_eq!(json(&extract_mybatis("utf16.xml", xml)), want);
}

#[test]
fn non_mapper_xml_is_its_file_node_alone() {
    let result = extract_mybatis("log4j.xml", "<?xml version=\"1.0\"?><Configuration><Loggers><Root level=\"info\"/></Loggers></Configuration>\n");
    assert_eq!(result.nodes.len(), 1);
    assert_eq!(result.nodes[0].kind, NodeKind::File);
    assert!(result.edges.is_empty() && result.unresolved_references.is_empty() && result.errors.is_empty());
    assert!(result.duration_ms >= 0.0);
}

#[test]
fn incomplete_mapper_keeps_only_closed_statements() {
    let xml = r#"<mapper namespace="a.B"><select id="a">SELECT 1 <update id="b">U</update><sql id="noclose">x"#;
    assert_eq!(qnames(xml), ["a.B::b"]);
    let cdata = r#"<mapper namespace="n"><![CDATA[ <!-- <update id="live">U</update>"#;
    assert_eq!(qnames(cdata), ["n::live"]);
}

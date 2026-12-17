// codechi:test rit
use ::source_files::js::js_view;
use super::{find_mapper_root, MapperRoot};

fn root(text: &str) -> Option<MapperRoot> {
    let units: Vec<u16> = text.encode_utf16().collect();
    find_mapper_root(&units, &js_view(&units))
}

#[test]
fn a_mybatis_mapper_with_its_body() {
    let text = "<?xml?>\n<mapper namespace='a.B'>BODY</mapper>";
    let r = root(text).unwrap();
    assert_eq!((r.namespace.as_str(), r.ibatis), ("a.B", false));
    assert_eq!(&text[r.body_start..r.body_end], "BODY");
}

#[test]
fn an_unclosed_root_runs_to_the_end() {
    let r = root("<mapper namespace=\"n\">tail").unwrap();
    assert_eq!((r.body_start, r.body_end), (22, 26));
}

#[test]
fn an_ibatis_sql_map_with_or_without_a_namespace() {
    let r = root("<sqlMap namespace=\"Account\">x</sqlMap>").unwrap();
    assert_eq!((r.namespace.as_str(), r.ibatis), ("Account", true));
    let r = root("<sqlMap>\n</sqlMap>").unwrap();
    assert_eq!((r.namespace.as_str(), r.ibatis, r.body_start, r.body_end), ("", true, 8, 9));
}

#[test]
fn a_mapper_without_a_namespace_falls_through_to_a_sql_map() {
    let r = root("<mapper><select id=\"x\">X</select></mapper><sqlMap namespace=\"S\">Y</sqlMap>").unwrap();
    assert_eq!((r.namespace.as_str(), r.ibatis), ("S", true));
    assert_eq!(root("<mapper><select id=\"x\">X</select></mapper>"), None);
}

#[test]
fn non_mapper_xml_has_none() {
    assert_eq!(root("<project><groupId>x</groupId></project>"), None);
    assert_eq!(root("<mapperx namespace=\"n\">"), None);
    assert_eq!(root("<sqlMapConfig></sqlMapConfig>"), None);
}

#[test]
fn in_an_ibatis_config_the_root_is_the_first_sql_map_element_not_the_config() {
    // The fork's test pins only that such a file has no statements; its root is the `<sqlMap resource/>` entry.
    let r = root("<sqlMapConfig><sqlMap resource=\"a.xml\"/></sqlMapConfig>").unwrap();
    assert_eq!((r.namespace.as_str(), r.ibatis, r.body_start), ("", true, 40));
}

#[test]
fn offsets_are_utf16_units() {
    let text = "<!-- \u{1F600} --><mapper namespace=\"n\">B</mapper>";
    let r = root(text).unwrap();
    assert_eq!(r.body_start, 11 + 22, "the comment is 11 units: the emoji is two");
}

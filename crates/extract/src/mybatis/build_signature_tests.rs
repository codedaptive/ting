// codechi:test zut
use super::build_signature;

fn sig(verb: &str, attrs: &str) -> String {
    build_signature(verb, &attrs.encode_utf16().collect::<Vec<u16>>())
}

#[test]
fn a_sql_fragment_is_its_tag() {
    assert_eq!(sig("sql", " id=\"c\" resultType=\"R\""), "<sql>");
}

#[test]
fn the_verb_then_param_result_and_database_id() {
    assert_eq!(sig("select", " id=\"x\""), "SELECT");
    assert_eq!(sig("delete", " databaseId=\"pg\" resultType=\"R\" parameterType=\"P\" id=\"d\""), "DELETE param=P result=R databaseId=pg");
    assert_eq!(sig("select", " id='getById' resultType='User' parameterType='int'"), "SELECT param=int result=User");
    assert_eq!(sig("procedure", " resultClass=\"Account\""), "PROCEDURE");
}

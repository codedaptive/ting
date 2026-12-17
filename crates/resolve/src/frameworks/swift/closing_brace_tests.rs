// codechi:test zut
use super::closing_brace::closing_brace;

#[test]
fn strings_escapes_and_nested_blocks_do_not_end_the_route_body() {
    let body = r#"{ let s = "say \"}\" {"; if true { call() } } tail"#;
    assert_eq!(closing_brace(body, 0), body.rfind('}'));
    assert_eq!(closing_brace("{ call()", 0), None);
    assert_eq!(closing_brace("{}", 0), Some(1));
}

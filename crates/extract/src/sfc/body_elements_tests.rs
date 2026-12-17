// codechi:test rit
use super::body_elements;
use ::source_files::js::js_view;

#[test]
fn keeps_whole_elements_in_source_order_including_empty_bodies() {
    let view = b"x<style></style>y<script setup>\nrun()\n</script>z";
    assert_eq!(body_elements(view), vec![1..16, 17..47]);
}

#[test]
fn a_self_closing_element_consumes_its_tag_before_body_filtering() {
    let prefix = b"<script src='a' /><style/><div>markup</div>";
    let body = b"<script>real()</script><style>css</style>";
    let view = [prefix.as_slice(), body.as_slice()].concat();
    assert_eq!(body_elements(&view), vec![prefix.len()..prefix.len() + 23, prefix.len() + 23..view.len()]);
}

#[test]
fn accepts_javascript_whitespace_in_attributes_and_closing_tags() {
    let units: Vec<u16> = "<script\u{2003}setup>run()</script\u{a0}> <style\nscoped>css</style\t\r\n>".encode_utf16().collect();
    let view = js_view(&units);
    let ranges = body_elements(&view);
    assert_eq!(ranges.len(), 2);
    assert_eq!(&view[ranges[0].clone()], b"<script\xA0setup>run()</script\xA0>");
    assert_eq!(&view[ranges[1].clone()], b"<style\nscoped>css</style\t\r\n>");
}

#[test]
fn a_body_ends_at_the_first_closing_tag_of_its_own_name() {
    let view = b"<script></style><script>nested</script>tail</script><style>css</style>";
    assert_eq!(body_elements(view), vec![0..39, 52..70]);
}

#[test]
fn matching_is_case_sensitive_and_requires_the_exact_tag_name() {
    assert!(body_elements(b"<SCRIPT>x</SCRIPT><scripture>x</scripture><styles>x</styles>").is_empty());
    assert!(body_elements(b"<script>unclosed<style>unclosed").is_empty());
    assert!(body_elements(b"<script/><style src='x' />").is_empty());
}

#[test]
fn an_attribute_slash_does_not_make_a_body_element_self_closing() {
    let view = b"<script src='a/b'>run()</script><style media='a/b'>css</style>";
    assert_eq!(body_elements(view), vec![0..32, 32..view.len()]);
}

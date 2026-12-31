// codechi:test zut
use super::go_capture;
use regex::Regex;

#[test]
fn returns_the_first_group_or_none() {
    let pattern = Regex::new(r"^x([a-z]+)").ok();
    assert_eq!(go_capture(&pattern, "xabc1"), Some("abc"));
    assert_eq!(go_capture(&pattern, "yabc"), None);
    assert_eq!(go_capture(&None, "xabc"), None);
}

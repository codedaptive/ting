// codechi:test zit
use crate::discover::optional_rules;

#[test]
fn is_none_for_no_patterns() {
    assert!(optional_rules(&[]).is_none());
    assert!(optional_rules(&["static/".to_string()]).unwrap().ignores("static/a.ts"));
}

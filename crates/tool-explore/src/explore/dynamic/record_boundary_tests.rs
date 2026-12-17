// codechi:test zit
use super::*;
#[test]
fn form_and_key_both_decide_duplicates() {
    let site = |form: &str, key: &str| BoundaryMatch {
        form: form.into(),
        label: "label".into(),
        snippet: "first".into(),
        line: 1,
        key: Some(key.into()),
        key_is_type: None,
        more_sites: None,
    };
    let mut out = Vec::new();
    record_boundary(&mut out, site("f", "key"));
    record_boundary(&mut out, site("f", "key"));
    record_boundary(&mut out, site("other", "key"));
    record_boundary(&mut out, site("f", "other"));
    assert_eq!(out.len(), 3);
    assert_eq!(out[0].more_sites, Some(1));
    assert_eq!(out[0].snippet, "first");
}

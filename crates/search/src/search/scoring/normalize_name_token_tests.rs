// codechi:test zut
//! `normalize_name_token`.

use crate::search::scoring::normalize_name_token;

#[test]
fn lowercases_and_keeps_ascii_alphanumerics_only() {
    assert_eq!(
        normalize_name_token("@acme/SuperBiz-Agent_2"),
        "acmesuperbizagent2"
    );
    assert_eq!(normalize_name_token("Größe"), "gre");
    assert_eq!(normalize_name_token(""), "");
}

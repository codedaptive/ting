// codechi:test zut
#[allow(unused_imports)]
use super::explore_diagnostics_tests::diag;
use super::*;
#[test]
fn contract() {
    assert_eq!(
        diagnostic_flags(&serde_json::json!({"named":true,"spine":true})),
        "named spine"
    );
}

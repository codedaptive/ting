// codechi:test zut
use super::server_info;
use serde_json::json;

#[test]
fn names_ccting_with_the_crate_version() {
    assert_eq!(
        server_info(),
        json!({"name": "ccting", "version": env!("CARGO_PKG_VERSION")})
    );
}

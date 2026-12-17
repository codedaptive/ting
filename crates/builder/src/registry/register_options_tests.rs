// codechi:test zut
use super::RegisterOptions;

#[test]
fn register_options_default_to_no_seed_or_metadata() {
    assert_eq!(
        RegisterOptions::default(),
        RegisterOptions { seeded: false, common_dir: None, seed_nonce: None, base: None, kind: None }
    );
}

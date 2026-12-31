// codechi:test zut
use super::RegisterOptions;

#[test]
fn register_options_default_to_no_metadata() {
    assert_eq!(
        RegisterOptions::default(),
        RegisterOptions { common_dir: None, base: None, kind: None }
    );
}

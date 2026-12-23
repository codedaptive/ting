// codechi:test zut
use super::register_root::register_root;
use crate::registry::RegisteredProject;

#[test]
fn register_root_returns_only_the_canonical_root() {
    let root = std::env::current_dir().unwrap();
    for path in [root.clone(), root.join("."), std::path::PathBuf::from(".")] {
        assert_eq!(
            register_root(path.to_str().unwrap()),
            RegisteredProject {
                root: root.to_str().unwrap().to_owned(),
                common_dir: None,
                flags: 0,
                registered_at: String::new(),
                seed_nonce: None,
            },
            "{path:?}"
        );
    }
}

// codechi:test zut
use super::is_rust_prelude_name::is_rust_prelude_name;

#[test]
fn prelude_names_and_others() {
    for name in ["Ok", "Result", "drop", "FnOnce"] {
        assert!(is_rust_prelude_name(name), "{name}");
    }
    for name in ["Error", "spawn", "HashMap"] {
        assert!(!is_rust_prelude_name(name), "{name}");
    }
}

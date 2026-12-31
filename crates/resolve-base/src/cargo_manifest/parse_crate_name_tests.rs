// codechi:test zut
use super::parse_crate_name;

#[test]
fn crate_name_prefers_lib_name_to_package_name() {
    for (text, expected) in [
        ("[package]\nname = \"axum-core\"\n[lib]\nname = \"other\"\n", Some("other")),
        ("[package]\nname = \"axum-core\"\n", Some("axum_core")),
        ("[package]\nname = \"axum-core\"\n[lib]\npath = \"src/lib.rs\"\n[[bin]]\nname = \"tool\"\n", Some("axum_core")),
        ("[workspace]\nmembers = []\n", None),
        ("[lib]\nname = \"other\"\n", Some("other")),
    ] {
        assert_eq!(parse_crate_name(text).as_deref(), expected, "{text}");
    }
}

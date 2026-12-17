// codechi:test zut
use super::parse_lib_name;

#[test]
fn lib_name_is_limited_to_the_lib_section() {
    for (text, expected) in [
        ("[lib]\nname = \"other\"\n", Some("other")),
        ("[lib]\nname = \"  other  \"\n", Some("other")),
        ("[lib]\npath = \"src/lib.rs\"\n[[bin]]\nname = \"tool\"\n", None),
        ("[workspace]\nmembers = []\n", None),
        ("[package]\nname=\"x\"\n", None),
    ] {
        assert_eq!(parse_lib_name(text).as_deref(), expected, "{text}");
    }
}

// codechi:test zut
//! Component paths as COMPONENT_PATH accepts them.

use super::is_component_path;

#[test]
fn zut_is_component_path_accepts_dotted_names_and_refuses_the_rest() {
    for (name, expected) in [
        ("Batch", true),
        ("contenscms.core.queue.Batch", true),
        ("_a.b$c.d-e", true),
        ("", false),
        ("a..b", false),
        (".a", false),
        ("a.", false),
        ("1a.b", false),
        ("a.$b", false),
        ("#root#.batch", false),
        ("a b", false),
    ] {
        assert_eq!(is_component_path(name), expected, "{name:?}");
    }
}

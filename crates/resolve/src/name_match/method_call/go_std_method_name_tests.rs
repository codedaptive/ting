// codechi:test zut
//! Go's standard method names.

use super::go_std_method_name::go_std_method_name;

#[test]
fn zut_go_std_method_name() {
    // name-matcher.ts:7653-7657 GO_STD_METHODS: the first and last names and one from each line between are in; the
    // names the fork leaves out because project types carry them, and another case, are out.
    for (name, std) in [
        ("String", true),
        ("RUnlock", true),
        ("Unix", true),
        ("Kind", true),
        ("Get", false),
        ("Close", false),
        ("Next", false),
        ("string", false),
        ("Done", false),
    ] {
        assert_eq!(go_std_method_name(name), std, "{name}");
    }
}

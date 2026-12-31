// codechi:test zut
//! .NET's standard method names as VB.NET writes them.

use super::vbnet_std_method_name::vbnet_std_method_name;

#[test]
fn zut_vbnet_std_method_name() {
    // name-matcher.ts:6723-6724, :6855-6857: C#'s list lowercased, the name lowercased before the lookup, so any case
    // of a listed name is in (`Ta\u{212A}e`: the Kelvin sign lowercases to `k`); a name off the list is out.
    for (name, std) in [
        ("ToString", true),
        ("tostring", true),
        ("TOSTRING", true),
        ("firstordefault", true),
        ("SetLength", true),
        ("setlength", true),
        ("Ta\u{212A}e", true),
        ("ToStrin", false),
        ("NullOrWhiteSpace", false),
        ("showinfo", false),
    ] {
        assert_eq!(vbnet_std_method_name(name), std, "{name}");
    }
}

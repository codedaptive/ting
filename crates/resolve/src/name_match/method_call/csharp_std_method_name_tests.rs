// codechi:test zut
//! .NET's standard method names.

use super::csharp_std_method_name::csharp_std_method_name;

#[test]
fn zut_csharp_std_method_name() {
    // name-matcher.ts:6708-6721 CSHARP_STD_METHODS: its first and last names and some between are in; a name off the
    // list or written in another case is out.
    for (name, std) in [
        ("ToString", true),
        ("Add", true),
        ("TryGetValue", true),
        ("WriteLineAsync", true),
        ("FirstOrDefault", true),
        ("ConfigureAwait", true),
        ("HasFlag", true),
        ("SetLength", true),
        ("tostring", false),
        ("toString", false),
        ("Get", false),
        ("NullOrWhiteSpace", false),
        ("ShowInfo", false),
    ] {
        assert_eq!(csharp_std_method_name(name), std, "{name}");
    }
}

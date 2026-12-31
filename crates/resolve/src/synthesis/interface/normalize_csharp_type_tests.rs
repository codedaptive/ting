// codechi:test zut
//! `normalize_csharp_type` (4fdda779, override-parameters.ts:27-32, :303-316).

use super::normalize_csharp_type::normalize_csharp_type;

#[test]
fn normalize_csharp_type_drops_qualifiers_and_names_keywords() {
    for (ty, expected) in [
        ("string", "string"),
        ("System.Collections.Generic.List<String>", "List<string>"),
        ("global::System.Int32", "int"),
        ("Dictionary<string,  int>", "Dictionary<string,int>"),
        ("ref   int", "ref int"),
        ("Foo . Bar", "Bar"),
        ("UInt64", "ulong"),
        ("Int32Wrapper", "Int32Wrapper"),
        ("Action<ToastSettings>?", "Action<ToastSettings>?"),
    ] {
        assert_eq!(normalize_csharp_type(ty), expected, "{ty}");
    }
}

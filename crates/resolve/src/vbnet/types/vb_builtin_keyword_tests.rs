// codechi:test zut
use super::vb_builtin_keyword;

// Fork vbnet-receivers.ts:72-78.
#[test]
fn zut_vb_builtin_keyword_maps_keywords_and_dotnet_names() {
    let rows = [
        ("integer", Some("integer")),
        ("int32", Some("integer")),
        ("int16", Some("short")),
        ("uint64", Some("ulong")),
        ("datetime", Some("date")),
        ("string", Some("string")),
        ("object", Some("object")),
        ("Integer", None),
        ("list", None),
        ("", None),
    ];
    for (lower, want) in rows {
        assert_eq!(vb_builtin_keyword(lower), want, "{lower}");
    }
}

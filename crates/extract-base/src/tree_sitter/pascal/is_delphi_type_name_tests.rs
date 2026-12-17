// codechi:test zut
use super::is_delphi_type_name;

// `/^[TI][A-Z]/` (tree-sitter.ts:9501, 9632).
#[test]
fn a_t_or_i_then_a_capital() {
    for (name, expected) in [("TFoo", true), ("IFoo", true), ("TA", true), ("Tfoo", false), ("T", false), ("FPanel", false), ("", false)]
    {
        assert_eq!(is_delphi_type_name(name), expected, "{name}");
    }
}

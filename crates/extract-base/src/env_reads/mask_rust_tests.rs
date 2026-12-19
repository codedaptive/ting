// codechi:test zut
use super::mask_rust::mask_rust;

#[test]
fn mask_rust_cases() {
    for (text, expected) in [
        ("'a: loop { break 'a; }", "'a: loop { break 'a; }"),
        (r"'é' '\n' '\'' '\u{1F600}'", "'  ' '  ' '  ' '         '"),
        (r###"br##"x"#y"##"###, r###"br##"    "##"###),
        ("b\"x\ny\" c\"z\"", "b\" \n \" c\" \""),
    ] {
        assert_eq!(mask_rust(text), expected, "{text:?}");
    }
}

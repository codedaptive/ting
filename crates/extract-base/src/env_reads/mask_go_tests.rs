// codechi:test zut
use super::mask_go::mask_go;

#[test]
fn mask_go_cases() {
    for (text, expected) in [
        ("`x\\` y", "`  ` y"),
        (r"'\'' 'é'", "'  ' '  '"),
        ("`x\ny`", "` \n `"),
    ] {
        assert_eq!(mask_go(text), expected, "{text:?}");
    }
}

// codechi:test zut
//! Bare-script detection skips the BOM, whitespace and comments before the first token.

use super::is_bare_script_cfml;

#[test]
fn zut_the_first_real_token_decides() {
    for (source, expected) in [
        ("component {}", true),
        ("<cfcomponent></cfcomponent>", false),
        ("\u{feff}\r\n\t // a\n/* b\n c */ <cfset x = 1>", false),
        ("// only a comment", true),
        ("/* unclosed <cfif>", true),
        ("", true),
        ("  \n ", true),
        ("/ <", true),
        ("<!--- note ---> component {}", false),
    ] {
        assert_eq!(is_bare_script_cfml(source), expected, "{source:?}");
    }
}

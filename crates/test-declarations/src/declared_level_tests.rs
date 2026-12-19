// codechi:test zut
use crate::{declared_level, CommentForms};

#[test]
fn first_valid_declaration_in_the_header_wins() {
    for (language, text, expected) in [
        (
            "rust",
            "/* licence\n */\n// codechi:test Bad\n// codechi:test a-2\n// codechi:test zit\nfn f() {}",
            "a-2",
        ),
        ("python", "#!/usr/bin/python\r\n\r\n # codechi:test zit\r\npass", "zit"),
        ("rust", "\u{feff}// codechi:test zut", "zut"),
        ("rust", "#!/usr/bin/env rust-script\n// codechi:test zit", "zit"),
        ("c", "/* codechi:test zut */", "zut"),
        ("pascal", "{ codechi:test zut }", "zut"),
        ("xml", "<!-- codechi:test zit -->", "zit"),
    ] {
        let forms = CommentForms::of(language).unwrap();
        assert_eq!(declared_level(text, &forms).as_deref(), Some(expected), "{language}: {text:?}");
    }
}

#[test]
fn ignores_late_malformed_and_foreign_comments() {
    let rust = CommentForms::of("rust").unwrap();
    for text in [
        "fn f() {}\n// codechi:test zut",
        "// codechi:test bad_level",
        "// codechi:test zut extra",
        "// codechi:test",
        "# codechi:test zit",
        "/* start\n// codechi:test zut\n*/",
        "#[cfg(test)]\n// codechi:test zut",
        "#![allow(x)]\n// codechi:test zut",
        "/* codechi:test zut */ fn f() {}",
        "/*\ncodechi:test zut\n*/",
    ] {
        assert_eq!(declared_level(text, &rust), None, "{text:?}");
    }
}

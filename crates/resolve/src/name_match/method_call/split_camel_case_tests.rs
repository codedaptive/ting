// codechi:test zut
//! A name's words.

use super::split_camel_case::split_camel_case;

#[test]
fn camel_case_acronyms_and_separators() {
    assert_eq!(
        split_camel_case("permissionEngine"),
        ["permission", "Engine"]
    );
    assert_eq!(split_camel_case("HTTPServer"), ["HTTP", "Server"]);
    assert_eq!(
        split_camel_case("web_push.request"),
        ["web", "push", "request"]
    );
    assert_eq!(
        split_camel_case("Kit::ImageCache"),
        ["Kit", "Image", "Cache"]
    );
}

#[test]
fn one_letter_words_drop() {
    assert!(split_camel_case("a.b_c").is_empty());
    assert_eq!(split_camel_case("aB"), Vec::<String>::new());
}

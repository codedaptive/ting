// codechi:test zut
//! Languages whose receivers may be typed members.

use super::is_member_typed_language::is_member_typed_language;
use ::shared::Language;

#[test]
fn the_four_member_typed_languages() {
    for l in [
        Language::Csharp,
        Language::Java,
        Language::Kotlin,
        Language::Swift,
    ] {
        assert!(is_member_typed_language(l), "{l:?}");
    }
    for l in [
        Language::Rust,
        Language::Go,
        Language::Typescript,
        Language::Objc,
    ] {
        assert!(!is_member_typed_language(l), "{l:?}");
    }
}

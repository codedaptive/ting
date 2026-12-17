// codechi:test zut
//! Languages where a bare capitalized call constructs.

use super::constructs_via_bare_call::constructs_via_bare_call;
use ::shared::Language;

#[test]
fn swift_and_its_kin_construct_java_and_csharp_do_not() {
    for l in [
        Language::Swift,
        Language::Kotlin,
        Language::Scala,
        Language::Dart,
        Language::Pascal,
    ] {
        assert!(constructs_via_bare_call(l), "{l:?}");
    }
    for l in [
        Language::Java,
        Language::Csharp,
        Language::Rust,
        Language::Typescript,
    ] {
        assert!(!constructs_via_bare_call(l), "{l:?}");
    }
}

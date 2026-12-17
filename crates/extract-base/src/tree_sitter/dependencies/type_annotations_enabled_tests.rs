// codechi:test zut
use super::type_annotations_enabled;
use ::shared::Language;
#[test]
fn typed_languages_enable_annotations_but_javascript_and_erlang_do_not() {
    for language in [
        Language::Typescript,
        Language::Rust,
        Language::Csharp,
        Language::Go,
    ] {
        assert!(type_annotations_enabled(language));
    }
    for language in [Language::Javascript, Language::Erlang, Language::Unknown] {
        assert!(!type_annotations_enabled(language));
    }
}

// Pinned (f2b04c92 src/extraction/tree-sitter.ts:8278-8283, TYPE_ANNOTATION_LANGUAGES): the whole table of
// twelve, not the four samples above. The non-listed set covers the neighbours a wrong table would admit.
#[test]
fn recovery_u3_annotation_gate_is_exactly_the_pinned_twelve_languages() {
    for language in [
        Language::Typescript,
        Language::Tsx,
        Language::Arkts,
        Language::Dart,
        Language::Kotlin,
        Language::Swift,
        Language::Rust,
        Language::Go,
        Language::Java,
        Language::Csharp,
        Language::Scala,
        Language::Php,
    ] {
        assert!(type_annotations_enabled(language), "{language:?}");
    }
    for language in [
        Language::Javascript,
        Language::Jsx,
        Language::Python,
        Language::C,
        Language::Cpp,
        Language::Ruby,
        Language::Erlang,
        Language::Unknown,
    ] {
        assert!(!type_annotations_enabled(language), "{language:?}");
    }
}

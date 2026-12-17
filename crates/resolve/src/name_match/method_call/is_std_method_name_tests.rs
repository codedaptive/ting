// codechi:test zut
//! Standard-library method names.

use super::is_std_method_name::is_std_method_name;
use crate::name_match::is_std_method_name as public_is_std_method_name;
use ::shared::Language;

#[test]
fn zut_is_std_method_name_public_path_dispatches_by_language() {
    assert!(public_is_std_method_name(Language::Rust, "unwrap"));
    assert!(public_is_std_method_name(Language::Swift, "sorted"));
    assert!(!public_is_std_method_name(Language::Java, "sorted"));
}

#[test]
fn zut_swifts_list_and_none_yet_for_the_others() {
    assert!(is_std_method_name(Language::Swift, "sorted"));
    assert!(is_std_method_name(Language::Swift, "map"));
    assert!(!is_std_method_name(Language::Swift, "imageCachedType"));
    assert!(!is_std_method_name(Language::Java, "map"));
}

#[test]
fn zut_u3_rust_names_the_shared_broad_list_and_leaves_out_the_owner_specific_ones() {
    // fork name-matcher.ts:6875-6889 RUST_STD_METHODS: the Option/Result/iterator/collection names a project type
    // rarely carries itself. `get` and `set` are left out (serde's `Attr::set`, clap's own `get`).
    assert!(is_std_method_name(Language::Rust, "unwrap"));
    assert!(is_std_method_name(Language::Rust, "map"));
    assert!(is_std_method_name(Language::Rust, "len"));
    assert!(!is_std_method_name(Language::Rust, "get"));
    assert!(!is_std_method_name(Language::Rust, "set"));
    assert!(!is_std_method_name(Language::Rust, "short"));
}

#[test]
fn zut_python_answers_from_its_list_and_the_js_family_has_none() {
    // name-matcher.ts:6732-6739 PYTHON_STD_METHODS; :6818-6833 gives JavaScript and TypeScript no list.
    assert!(is_std_method_name(Language::Python, "setdefault"));
    assert!(is_std_method_name(Language::Python, "append"));
    assert!(!is_std_method_name(Language::Python, "unwrap"));
    assert!(!is_std_method_name(Language::Python, "to_wire"));
    assert!(!is_std_method_name(Language::Javascript, "get"));
    assert!(!is_std_method_name(Language::Typescript, "map"));
}

#[test]
fn zut_dart_answers_from_its_list() {
    // name-matcher.ts:6860-6868 DART_STD_METHODS holds `endsWith` and `firstWhere`, not Python's `endswith`.
    assert!(is_std_method_name(Language::Dart, "endsWith"));
    assert!(is_std_method_name(Language::Dart, "firstWhere"));
    assert!(!is_std_method_name(Language::Dart, "endswith"));
}

#[test]
fn zut_csharp_answers_from_its_list() {
    // name-matcher.ts:6820ff stdMethodNames gives C# CSHARP_STD_METHODS (:6708-6721), case as written.
    assert!(is_std_method_name(Language::Csharp, "ToString"));
    assert!(is_std_method_name(Language::Csharp, "FirstOrDefault"));
    assert!(!is_std_method_name(Language::Csharp, "tostring"));
    assert!(!is_std_method_name(Language::Csharp, "NullOrWhiteSpace"));
}

#[test]
fn zut_vbnet_answers_from_csharps_list_in_any_case() {
    // name-matcher.ts:6824 stdMethodNames gives VB.NET VBNET_STD_METHODS (:6723-6724), read lowercased (:6855-6857):
    // `ToString` in any case is on it, the project's `ShowInfo` is not; C# still takes only `ToString` as written.
    for (language, name, std) in [
        (Language::Vbnet, "ToString", true),
        (Language::Vbnet, "tostring", true),
        (Language::Vbnet, "ADDRANGE", true),
        (Language::Vbnet, "ShowInfo", false),
        (Language::Csharp, "tostring", false),
    ] {
        assert_eq!(is_std_method_name(language, name), std, "{language:?} {name}");
    }
}

#[test]
fn zut_kotlin_and_scala_answer_from_their_own_lists() {
    // name-matcher.ts:6818-6833 stdMethodNames: Kotlin's list (:6686-6699) holds `firstOrNull` and `forEach`, Scala's
    // (:6746-6756) `foreach` and `mkString`; neither holds the other's spelling nor the project name `asErr`.
    for (language, name, std) in [
        (Language::Kotlin, "firstOrNull", true),
        (Language::Kotlin, "forEach", true),
        (Language::Kotlin, "foreach", false),
        (Language::Kotlin, "asErr", false),
        (Language::Scala, "foreach", true),
        (Language::Scala, "mkString", true),
        (Language::Scala, "forEach", false),
        (Language::Scala, "parse", false),
    ] {
        assert_eq!(is_std_method_name(language, name), std, "{language:?} {name}");
    }
}

#[test]
fn zut_ruby_answers_from_its_own_list() {
    // name-matcher.ts:6830 stdMethodNames gives Ruby RUBY_STD_METHODS (:6840-6853): `empty?` and `merge!` are on it,
    // Kotlin's `isEmpty` and the project's `raw_body` are not; Kotlin does not take Ruby's `empty?`.
    for (language, name, std) in [
        (Language::Ruby, "empty?", true),
        (Language::Ruby, "merge!", true),
        (Language::Ruby, "isEmpty", false),
        (Language::Ruby, "raw_body", false),
        (Language::Kotlin, "empty?", false),
    ] {
        assert_eq!(is_std_method_name(language, name), std, "{language:?} {name}");
    }
}

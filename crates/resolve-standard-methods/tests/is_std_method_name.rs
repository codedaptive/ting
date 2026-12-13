//! Standard-library method names.

use shared_model::Language;
use resolve_standard_methods::{is_std_method_name, is_std_method_name as public_is_std_method_name};

#[test]
fn is_std_method_name_public_path_dispatches_by_language() {
    assert!(public_is_std_method_name(Language::Rust, "unwrap"));
    assert!(public_is_std_method_name(Language::Swift, "sorted"));
    assert!(!public_is_std_method_name(Language::Java, "sorted"));
}

#[test]
fn u3_rust_names_the_shared_broad_list_and_leaves_out_the_owner_specific_ones() {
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
fn vbnet_answers_from_csharps_list_in_any_case() {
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
fn go_names_are_specific_to_receiver_guesses() {
    use resolve_standard_methods::{go_std_method_name, rust_std_method_name};
    assert!(go_std_method_name("String"));
    assert!(!go_std_method_name("Get"));
    assert!(!is_std_method_name(Language::Go, "String"));
    assert!(rust_std_method_name("unwrap"));
    assert!(!rust_std_method_name("get"));
}

//! Language families: the same language, or one family (jvm, web, native, dotnet, cfml).

use resolve_base_model::types::same_language_family;
use ::shared_model::Language::*;

#[test]
fn language_families_do_not_overlap() {
    assert!(same_language_family(Kotlin, Java));
    assert!(same_language_family(Tsx, Arkts));
    assert!(same_language_family(C, Swift));
    assert!(same_language_family(Razor, Vbnet));
    assert!(same_language_family(Cfscript, Cfml));
    assert!(!same_language_family(Python, Ruby));
    assert!(!same_language_family(Typescript, Java));
    assert!(!same_language_family(Python, Yaml));
}

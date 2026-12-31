// codechi:test zut
//! Language families: the same language, or one family (jvm, web, native, dotnet, cfml).

use super::same_language_family;
use ::shared::Language::*;

#[test]
fn a_language_is_its_own_family() {
    assert!(same_language_family(Python, Python));
    assert!(same_language_family(Unknown, Unknown));
}

#[test]
fn family_members_match_each_other() {
    assert!(same_language_family(Kotlin, Java));
    assert!(same_language_family(Tsx, Arkts));
    assert!(same_language_family(C, Swift));
    assert!(same_language_family(Razor, Vbnet));
    assert!(same_language_family(Cfscript, Cfml));
}

#[test]
fn other_pairs_do_not_match() {
    assert!(!same_language_family(Python, Ruby));
    assert!(!same_language_family(Typescript, Java));
    assert!(!same_language_family(Python, Yaml));
}

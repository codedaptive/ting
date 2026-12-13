//! `same_language_family`: may a same-language reference resolve across these two languages?

use ::shared_model::Language;

/// True when the languages are equal or share a family (fork `sameLanguageFamily`).
pub fn same_language_family(a: Language, b: Language) -> bool {
    if a == b {
        return true;
    }
    matches!((language_family(a), language_family(b)), (Some(fa), Some(fb)) if fa == fb)
}

/// The family of a language that shares one with others (a Kotlin `Foo.BAR` can name a Java `Foo`); `None` for a
/// language that is its own family.
pub(crate) fn language_family(language: Language) -> Option<&'static str> {
    use ::shared_model::language::Language::*;
    match language {
        Java | Kotlin | Scala => Some("jvm"),
        Swift | Objc | C | Cpp => Some("native"),
        Typescript | Tsx | Javascript | Jsx | Arkts | Svelte | Vue | Astro => Some("web"),
        Csharp | Razor | Vbnet => Some("dotnet"),
        Cfml | Cfscript => Some("cfml"),
        _ => None,
    }
}

/// True when the languages are equal or both are C, C++ or Objective-C (fork `sameRankingLanguage`,
/// `name-matcher.ts:181-194`). Those three share one table of names: a C function is called by its bare name from
/// C++ and Objective-C alike, and a `.h` file is C, C++ or Objective-C only as far as sniffing its text can tell.
/// Other families keep the language itself, since their files reach each other's names through imports.
pub fn same_ranking_language(a: Language, b: Language) -> bool {
    a == b || (is_c_linked(a) && is_c_linked(b))
}

fn is_c_linked(language: Language) -> bool {
    matches!(language, Language::C | Language::Cpp | Language::Objc)
}

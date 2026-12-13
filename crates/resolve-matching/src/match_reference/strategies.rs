use shared_model::Language;

/// The languages that take the unique-name last resort. The fork runs `matchFuzzy` for every language (step 4,
/// name-matcher.ts:32939-32941); the port admits those whose own fork fuzzy filters are ported: Swift, Objective-C and
/// Rust, and CFML, CFScript, CFQuery, Lua, Luau and COBOL. Ported for them: the case fold (:32139), the Dart
/// unnamed-extension refusal (:32147), the bare CFML call's component scope (:32152) and the Objective-C file-local
/// refusal (:32160).
pub(super) fn has_fuzzy_match(language: Language) -> bool {
    matches!(
        language,
        Language::Swift
            | Language::Objc
            | Language::Rust
            | Language::Cfml
            | Language::Cfscript
            | Language::Cfquery
            | Language::Lua
            | Language::Luau
            | Language::Cobol
    )
}

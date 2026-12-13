//! `is_member_typed_language`: does a receiver's type come from the members of the class around the call?

use shared_model::Language;

/// C#, Java, Kotlin and Swift (fork `MEMBER_TYPED_LANGUAGES`): a receiver no local declares may be a field or property
/// of the class around the call, typed in its declaration (`inferMemberReceiverType`).
pub fn is_member_typed_language(language: Language) -> bool {
    matches!(
        language,
        Language::Csharp | Language::Java | Language::Kotlin | Language::Swift
    )
}

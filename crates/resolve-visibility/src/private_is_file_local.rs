//! `private_is_file_local`: does `private` keep a declaration to its own file?

use shared_model::Language;

/// The languages whose `private` is class- or file-local (fork `PRIVATE_IS_FILE_LOCAL`): Kotlin, Java, C#, Swift,
/// Scala and PHP. An Android `editor.apply()` resolved onto an unrelated class's `private fun apply`. (Swift's
/// `fileprivate` is indexed as `private` too.)
pub fn private_is_file_local(language: Language) -> bool {
    matches!(
        language,
        Language::Kotlin
            | Language::Java
            | Language::Csharp
            | Language::Swift
            | Language::Scala
            | Language::Php
    )
}

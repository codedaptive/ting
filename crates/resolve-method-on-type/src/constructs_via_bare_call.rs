//! `constructs_via_bare_call`: does a capitalized bare call construct its type in this language?

use shared_model::Language;

/// Whether an unprefixed capitalized call `Foo(args)` constructs `Foo` (fork `CONSTRUCTS_VIA_BARE_CALL`): Kotlin, Swift,
/// Scala (a case class or companion `apply`), Dart and Pascal (a typecast to `TFoo`). Java and C# need `new`, so a bare
/// `Foo()` there is a method call.
pub(crate) fn constructs_via_bare_call(language: Language) -> bool {
    matches!(
        language,
        Language::Kotlin | Language::Swift | Language::Scala | Language::Dart | Language::Pascal
    )
}

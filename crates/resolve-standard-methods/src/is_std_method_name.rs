//! `is_std_method_name`: is a name one of a language's standard-library method names?

use crate::csharp_std_method_name::csharp_std_method_name;
use crate::dart_std_method_name::dart_std_method_name;
use crate::kotlin_std_method_name::kotlin_std_method_name;
use crate::python_std_method_name::python_std_method_name;
use crate::ruby_std_method_name::ruby_std_method_name;
use crate::rust_std_method_name::rust_std_method_name;
use crate::scala_std_method_name::scala_std_method_name;
use crate::vbnet_std_method_name::vbnet_std_method_name;
use resolve_swift_builtins::is_swift_std_method_name;
use shared_model::Language;

/// Whether `name` is a standard-library method name of `language` (fork `isStdMethodName`, name-matcher.ts:6855-6857):
/// a by-name guess on an untyped receiver then needs the receiver to name the method's owner. Swift's list
/// (`swift/builtins`), Rust's broad shared list, Python's (`python_std_method_name`, :6732-6739), Dart's
/// (`dart_std_method_name`, :6860-6868), C#'s (`csharp_std_method_name`, :6708-6721), VB.NET's (C#'s names in any
/// case, `vbnet_std_method_name`, :6723-6724), Kotlin's (`kotlin_std_method_name`, :6686-6699), Scala's
/// (`scala_std_method_name`, :6746-6756) and Ruby's (`ruby_std_method_name`, :6840-6853) are ported; the other
/// languages of the fork's `stdMethodNames` (:6818-6833) answer no until their lists come with them, and the JS family
/// has none there. Returns true when `name` is on `language`'s list. `method_name_strategy` (the by-name method
/// guess), `capitalized_receiver_strategy` (a C# class's own method for such a name) and the VB.NET typed and path
/// calls (`match_receiver`, `resolve_framework_or_ordinary`) call it; it is public for the tools crates'
/// `tool-suspects` (its std-collision flag).
pub fn is_std_method_name(language: Language, name: &str) -> bool {
    match language {
        Language::Swift => is_swift_std_method_name(name),
        Language::Rust => rust_std_method_name(name),
        Language::Python => python_std_method_name(name),
        Language::Dart => dart_std_method_name(name),
        Language::Csharp => csharp_std_method_name(name),
        Language::Vbnet => vbnet_std_method_name(name),
        Language::Kotlin => kotlin_std_method_name(name),
        Language::Scala => scala_std_method_name(name),
        Language::Ruby => ruby_std_method_name(name),
        _ => false,
    }
}

//! `names_external_type`: is a receiver written as a type name?

use shared_model::Language;

/// Whether a receiver is written the way the language writes a type (fork `namesExternalType`): one capitalized
/// identifier; for Pascal a `T`/`E`/`I`-prefixed name or `Exception`; for Rust a name with a lowercase letter that is
/// not `Self` (a SCREAMING_CASE receiver is a static). Go, C and C++ receivers never are (the fork also lists CUDA and
/// Metal, which have no `Language` here). The caller rules the call out unless the project has a same-family node of
/// that name that `keeps_type_receiver_open` accepts.
pub fn names_external_type(receiver: &str, language: Language) -> bool {
    let capitalized = receiver.starts_with(|c: char| c.is_ascii_uppercase())
        && receiver
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_');
    if !capitalized {
        return false;
    }
    match language {
        Language::Pascal => {
            let b = receiver.as_bytes();
            receiver == "Exception"
                || (b.len() >= 2 && matches!(b[0], b'T' | b'E' | b'I') && b[1].is_ascii_uppercase())
        }
        Language::Rust => receiver != "Self" && receiver.bytes().any(|b| b.is_ascii_lowercase()),
        Language::Go | Language::C | Language::Cpp => false,
        _ => true,
    }
}

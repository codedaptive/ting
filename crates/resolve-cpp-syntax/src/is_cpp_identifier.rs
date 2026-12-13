//! `is_cpp_identifier`: whether a name is one C++ identifier, as the fork's type-name parser reads one.

/// Whether `name` matches the fork's `/^[A-Za-z_]\w*$/` (cpp-type-aliases.ts:130), where JavaScript's `\w` is ASCII:
/// a letter or `_`, then letters, digits and `_`. No `$`, no `::`, nothing outside ASCII.
pub(crate) fn is_cpp_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

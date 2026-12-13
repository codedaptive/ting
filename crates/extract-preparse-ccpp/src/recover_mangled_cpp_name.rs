//! A C/C++ function name still mangled by a macro the pre-parse does not blank (`MACRO Ret name(…)` reads as
//! "Ret name") recovers the token just before the parameters (c-cpp.ts `recoverMangledCppName` at 4fdda779). A name
//! with no inner space, an operator, a destructor, the `Ret (name)` idiom and a bare keyword stay as they are.

use regex::Regex;
use std::sync::LazyLock;

/// Bare type and qualifier tokens that are never the recovered name.
const CPP_PRIMITIVE_NAMES: [&str; 23] = [
    "bool", "void", "int", "char", "short", "long", "float", "double", "unsigned", "signed", "wchar_t", "char8_t",
    "char16_t", "char32_t", "char_t", "size_t", "auto", "const", "struct", "class", "enum", "union", "typename",
];

static PARENTHESIZED_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\S+\s+\([A-Za-z_][A-Za-z0-9_]*\)").unwrap_or_else(|err| panic!("invalid Ret (name) regex: {err}"))
});

pub(super) fn recover_mangled_cpp_name(name: String) -> String {
    if !name.chars().any(char::is_whitespace) || name.starts_with("operator") || name.starts_with('~') {
        return name;
    }
    if PARENTHESIZED_NAME.is_match(&name) {
        return name;
    }
    let before_params = name.split('(').next().unwrap_or_default();
    let Some(candidate) = before_params.split_whitespace().last() else {
        return name;
    };
    let identifier = candidate.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && candidate.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if !identifier || CPP_PRIMITIVE_NAMES.contains(&candidate) {
        return name;
    }
    candidate.to_string()
}

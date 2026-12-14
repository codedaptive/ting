//! Callee spellings no definition is named by, normalized after naming (f2b04c92 tree-sitter.ts:6429-6455).

use ::shared_model::Language;
use crate::cppmacro::strip_cpp_template_args;

/// A parenthesized type conversion or callee (Go `(*T)(x)`, C `(handler)(1)`) names the inner name; a C/C++ template
/// callee (`fn<T, 256>(args)`, `ns::fn<T>(args)`) drops its template arguments, except an `operator<` whose `<` is
/// the operator itself.
pub fn normalize_call_name(name: String, language: Language) -> String {
    let name = parenthesized_name(&name).unwrap_or(name);
    if name.contains('<') && matches!(language, Language::Cpp | Language::C) && !name.contains("operator") {
        return strip_cpp_template_args(&name);
    }
    name
}

/// `/^\(\s*\*?\s*([A-Za-z_][\w.]*)\s*\)$/`.
fn parenthesized_name(name: &str) -> Option<String> {
    let inner = name.strip_prefix('(')?.strip_suffix(')')?.trim();
    let inner = inner.strip_prefix('*').map_or(inner, str::trim_start);
    let named = inner.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && inner.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.');
    named.then(|| inner.to_string())
}

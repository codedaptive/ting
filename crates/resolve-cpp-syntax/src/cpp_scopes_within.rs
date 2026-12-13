//! `cpp_scopes_within`: a C++ scope and each scope enclosing it.

/// `qualified` and each enclosing scope, innermost first, ending with the global scope `""` (fork `scopesWithin`,
/// cpp-type-aliases.ts:179-184): `a::b`, `a`, `""` for `a::b`; only `""` for `""`.
pub fn cpp_scopes_within(qualified: &str) -> Vec<String> {
    let parts: Vec<&str> = if qualified.is_empty() {
        Vec::new()
    } else {
        qualified.split("::").collect()
    };
    (0..=parts.len()).rev().map(|i| parts[..i].join("::")).collect()
}

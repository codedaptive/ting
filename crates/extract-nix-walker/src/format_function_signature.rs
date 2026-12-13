//! nix.ts:114-121 `formatFunctionSignature`: a Nix function's signature from its curried parameters.

/// `()` for none; curried parameters joined by ` : `; a single one as written when it is already parenthesized or
/// a pattern (`{`, `@`), else wrapped in parentheses.
pub(crate) fn format_function_signature(params: &[String]) -> String {
    match params {
        [] => "()".to_string(),
        [param] if param.is_empty() => "()".to_string(),
        [param] if param.starts_with('(') || param.contains('{') || param.contains('@') => param.clone(),
        [param] => format!("({param})"),
        _ => params.join(" : "),
    }
}

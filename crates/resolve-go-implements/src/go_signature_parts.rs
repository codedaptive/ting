//! `go_signature_parts`: a stored Go signature split into its parameters and results (fork 4fdda779,
//! callback-synthesizer.ts:958-974, `goSignatureParts`).

use crate::go_list_items::go_list_items;

/// A Go signature as extraction stores it for a function or method (the parameter list's text, then the result's)
/// split into its parameters and results: `(ctx context.Context, a, b int) (int, error)` has the parameters
/// `ctx context.Context`, `a` and `b int` and the results `int` and `error`. A bare result (`error`, `*T`) is the one
/// result. `None` when the text has another shape: no leading `(`, a list that never closes, or text after the
/// result list.
pub(crate) fn go_signature_parts(signature: Option<&str>) -> Option<(Vec<String>, Vec<String>)> {
    let sig = signature?.trim();
    if !sig.starts_with('(') {
        return None;
    }
    let (params, end) = go_list_items(sig, 0)?;
    // `end` is the offset of the ASCII closing bracket, so `end + 1` is a character boundary.
    let rest = sig[end + 1..].trim();
    if !rest.starts_with('(') {
        let results = if rest.is_empty() { Vec::new() } else { vec![rest.to_string()] };
        return Some((params, results));
    }
    let (results, end) = go_list_items(rest, 0)?;
    rest[end + 1..].trim().is_empty().then_some((params, results))
}

/// How many parameters and results a Go signature has, as `params/results`:
/// `(ctx context.Context, keys ...string) (int, error)` is `2/2`, and a grouped `a, b int` is two parameters.
/// `None` when the signature doesn't read (`go_signature_parts`).
pub(crate) fn go_signature_arity(signature: Option<&str>) -> Option<String> {
    go_signature_parts(signature).map(|(params, results)| format!("{}/{}", params.len(), results.len()))
}

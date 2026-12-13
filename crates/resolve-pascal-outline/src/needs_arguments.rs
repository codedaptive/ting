//! `needs_arguments`: whether a Pascal routine has a parameter a call must pass.

use shared_model::Node;

/// Whether the parameter list the signature opens with (`(A: Integer; B: Boolean = False)`) holds a parameter
/// without a default value; false for a signature that does not start with `(` (the fork's `needsArguments`,
/// pascal-scope.ts:1214-1228).
pub fn needs_arguments(routine: &Node) -> bool {
    let Some(signature) = routine.signature.as_deref().map(str::trim) else {
        return false;
    };
    if !signature.starts_with('(') {
        return false;
    }
    let mut depth = 0usize;
    let mut end = signature.len();
    for (at, c) in signature.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    end = at;
                    break;
                }
            }
            _ => {}
        }
    }
    signature[1..end].split(';').any(|param| !param.trim().is_empty() && !param.contains('='))
}

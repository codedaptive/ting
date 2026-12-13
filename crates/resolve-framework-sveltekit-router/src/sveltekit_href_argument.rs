//! Which argument of a SvelteKit navigation call is the destination (fork frameworks/sveltekit-router.ts:115-120).

/// `goto('/x')` takes it first; `redirect(303, '/x')` puts the status first, so second. Any other name: `None`.
pub(crate) fn sveltekit_href_argument(name: &str) -> Option<usize> {
    match name {
        "goto" => Some(0),
        "redirect" => Some(1),
        _ => None,
    }
}

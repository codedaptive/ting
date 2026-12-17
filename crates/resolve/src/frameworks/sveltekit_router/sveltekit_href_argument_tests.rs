// codechi:test zut
use super::sveltekit_href_argument;

// Fork frameworks/sveltekit-router.ts:116-119.
#[test]
fn zut_goto_uses_first_argument() {
    assert_eq!(sveltekit_href_argument("goto"), Some(0));
}

// Fork frameworks/sveltekit-router.ts:116-119.
#[test]
fn zut_redirect_uses_second_argument() {
    assert_eq!(sveltekit_href_argument("redirect"), Some(1));
}

// Fork frameworks/sveltekit-router.ts:116-119.
#[test]
fn zut_unrelated_method_has_no_href_argument() {
    assert_eq!(sveltekit_href_argument("redirectTo"), None);
}

// codechi:test zit
//! Hand-built inputs for rustCallArgsEnd (fork name-matcher.ts:29692-29706).

use super::args_end::args_end;
use crate::rust::scopes::RustScopes;
use std::collections::HashMap;
use std::sync::OnceLock;

fn scopes(code: &str, close: &[(usize, usize)]) -> RustScopes {
    RustScopes {
        code: code.into(),
        line_starts: vec![0],
        fns: vec![],
        impls: vec![],
        close: close.iter().copied().collect::<HashMap<_, _>>(),
        events: vec![],
        open_after: vec![],
        bindings: OnceLock::new(),
    }
}

#[test]
fn zut_args_end_is_past_the_close_of_the_group() {
    let s = scopes("(a, b).len()", &[(0, 5), (10, 11)]);
    assert_eq!(args_end(&s, 0), Some(6));
}

#[test]
fn zut_args_end_skips_space_before_the_group() {
    let s = scopes("get (k)", &[(4, 6)]);
    assert_eq!(args_end(&s, 3), Some(7));
}

#[test]
fn zut_args_end_reads_past_a_turbofish() {
    let s = scopes("::<T> (x)", &[(6, 8)]);
    assert_eq!(args_end(&s, 0), Some(9));
}

#[test]
fn zut_args_end_path_without_angle_is_not_a_call() {
    let s = scopes("::x(y)", &[(3, 5)]);
    assert_eq!(args_end(&s, 0), None);
}

#[test]
fn zut_args_end_without_paren_is_none() {
    let s = scopes(".field", &[]);
    assert_eq!(args_end(&s, 0), None);
}

#[test]
fn zut_args_end_unclosed_paren_is_none() {
    let s = scopes("(a", &[]);
    assert_eq!(args_end(&s, 0), None);
}

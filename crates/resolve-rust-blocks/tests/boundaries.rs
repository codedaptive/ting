use resolve_rust_blocks::*;
use resolve_scope_data::{RustFn, RustScopes};
use std::collections::HashMap;

#[test]
fn nested_ranges() {
    let code = "trait A { impl B { x } }";
    let last = code.len() - 1;
    let close = HashMap::from([(8, last), (17, 21)]);
    let make = |from, to| RustFn {
        at: from, from, to, params_end: from, body: from,
        generics: String::new(), where_clause: String::new(),
    };
    let s = RustScopes {
        code: code.into(), line_starts: vec![0], fns: vec![make(8, last), make(17, 21)],
        impls: read_impls(code, &close), close, events: vec![8, 17, 21, last],
        open_after: vec![Some(8), Some(17), Some(8), None], bindings: Default::default(),
    };
    assert_eq!(block_at(&[8], &[Some(8)], &HashMap::new(), 25, 9), Some((8, 25)));
    assert_eq!(rust_inner_block_at(&s, 8), None);
    assert_eq!(rust_inner_block_at(&s, 21), Some((17, 21)));
    assert_eq!(rust_inner_block_at(&s, 22), Some((8, last)));
    assert_eq!(rust_inner_block_at(&s, last + 1), None);
    for at in [17, 21] {
        assert_eq!(rust_fn_at(&s, at).unwrap().from, 17);
        assert!(rust_impl_at(&s, at).unwrap().is_trait);
    }
    assert!(rust_fn_at(&s, 0).is_none());
    assert!(rust_impl_at(&s, last).is_none());
    assert!(!rust_impl_at(&s, 19).unwrap().is_trait);
    assert_eq!(read_impls("impl T {", &HashMap::new())[0].to, 8);
    assert!(read_impls("fn f() -> impl T {} impl<X", &HashMap::new()).is_empty());
}

#[test]
fn names_and_paths() {
    assert_eq!(simple_binding("ref mut x", true), Some(("x", 8)));
    assert_eq!(simple_binding("mut x", false), Some(("x", 4)));
    assert_eq!(simple_binding("ref x", false), None);
    assert_eq!(simple_binding("(x,y)", true), None);
    assert_eq!(read_path("a::<T>::b()", 0), (vec!["a", "b"], 9));
    assert_eq!(read_path("()", 0), (vec![], 0));
    assert_eq!(read_path("a::<T", 0), (vec!["a"], 1));
}

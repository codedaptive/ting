// codechi:test zut
//! `StoreContext::method`'s mark (`Outermost`): which calls are outermost and count their time. A mark is `Some`
//! for an outermost call (it counts its call and its time) and `None` for a nested one (its call and no time). The
//! keys stand for two contexts' addresses. The profile's counts behind the mark need a real store: they are
//! crates/tessera/tests/resolve/store_context_profile.rs `zit_a_nested_method_call_adds_no_time`.

use std::panic::catch_unwind;
use std::thread;

use super::store_context_method::Outermost;

const A: usize = 0x1000;
const B: usize = 0x2000;

#[test]
fn zut_outermost_marks_one_call_per_context_and_thread() {
    // Two contexts on one thread are independent; a nested call on one context is not outermost.
    let outer_a = Outermost::enter(A);
    assert!(outer_a.is_some(), "a first call into A is outermost");
    let outer_b = Outermost::enter(B);
    assert!(outer_b.is_some(), "a call into B inside A's method is outermost for B");
    assert!(Outermost::enter(A).is_none(), "a call into A inside A's method is nested");
    assert!(Outermost::enter(B).is_none(), "a call into B inside B's method is nested");

    // A nested call's end leaves the outer call marked.
    drop(Outermost::enter(A));
    assert!(Outermost::enter(A).is_none(), "still inside A after a nested call ended");

    // Another thread is independent of this one's marks.
    let elsewhere = thread::spawn(|| Outermost::enter(A).is_some()).join();
    assert_eq!(elsewhere.ok(), Some(true), "a call into A on another thread is outermost");

    // The outer call's end unmarks: the next call is outermost again, and B's mark is untouched.
    drop(outer_a);
    assert!(Outermost::enter(B).is_none(), "ending A's call leaves B's mark");
    assert!(Outermost::enter(A).is_some(), "a call into A after A's call ended is outermost");
    drop(outer_b);
    assert!(Outermost::enter(B).is_some(), "a call into B after B's call ended is outermost");
}

#[test]
fn zut_outermost_a_panicking_body_leaves_no_mark() {
    let panicked = catch_unwind(|| {
        let _mark = Outermost::enter(A);
        panic!("the method's body panics");
    });
    assert!(panicked.is_err(), "the body panicked");
    assert!(Outermost::enter(A).is_some(), "a fresh call after the panic is outermost");
}

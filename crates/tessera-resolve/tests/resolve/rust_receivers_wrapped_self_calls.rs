//! Fork rust-wrapped-self-calls.test.ts (f2b04c92): a Rust method call reaches what Rust's method lookup picks. Through a
//! wrapper (`self: Pin<&mut Self>`, `self: Rc<Self>`, `read: Pin<&mut R>`) the wrapped type's own method taking `self`
//! that way comes first, then the wrapper's own, then the wrapped type's other methods; an inherent method comes before
//! a trait's of the same name; `(self.into_route)(state)` calls a field, not a method; a tuple has no named type's
//! method. Fixture copied from the fork's `beforeAll` (same files and lines). The fork's `callsAt` is
//! `Graph::call_targets_on_line`. Every fork case is ported; none is deferred.

use crate::support::e2e::Graph;

include!("../fixtures/rust/wrapped_self_calls.rs");

pub(crate) const CASES: &[crate::Case] = &[
    // fork :430-432: `self.poll_flush(cx)` (file.rs:32) is File's `poll_flush` (25), not the blanket `impl AsyncWrite for Pin<P>`.
    graph_case!("rit_a_call_through_self_pin_mut_self_is_the_types_own_method_taking_self_that_way", FILES;
        call_targets_on_line("src/file.rs", 32) => ["File::poll_flush@src/file.rs:25"],
    ),
    // fork :434-436: `self.poll_write(cx, buf)` in the trait's own provided body (io.rs:8).
    graph_case!("rit_a_call_through_self_pin_mut_self_in_a_trait_body_is_the_traits_method", FILES;
        call_targets_on_line("src/io.rs", 8) => ["AsyncWrite::poll_write@src/io.rs:5"],
    ),
    // fork :438-441: `Cursor<Vec<u8>>`'s impl (cursor.rs:9 -> 13) and `Cursor<Box<[u8]>>`'s (20 -> 24).
    graph_case!("rit_a_call_through_self_pin_mut_self_is_the_impl_blocks_own_method_when_one_type_has_several_impls", FILES;
        call_targets_on_line("src/cursor.rs", 9) => ["Cursor::poll_flush@src/cursor.rs:13"],
        call_targets_on_line("src/cursor.rs", 20) => ["Cursor::poll_flush@src/cursor.rs:24"],
    ),
    // fork :443-445: `self.get_mut()` (file.rs:27) is `Pin::get_mut`, not File's inherent `get_mut` (line 11).
    graph_case!("rit_a_call_through_self_pin_mut_self_is_pins_own_method_before_the_types_namesake", FILES;
        call_targets_on_line("src/file.rs", 27) => [],
    ),
    // fork :447-449: `self.complete()` (file.rs:26) reaches File's own private `complete` (15).
    graph_case!("rit_a_call_through_self_pin_mut_self_reaches_the_types_other_methods_through_it", FILES;
        call_targets_on_line("src/file.rs", 26) => ["File::complete@src/file.rs:15"],
    ),
    // fork :452-455: `read.poll_read(cx, buf)` (copy.rs:8) is `AsyncRead::poll_read` (io.rs:16).
    graph_case!("rit_a_call_on_a_value_declared_pin_mut_t_is_the_bounds_method_never_a_blanket_impls_self_pin_mut", FILES;
        call_targets_on_line("src/copy.rs", 8) => ["AsyncRead::poll_read@src/io.rs:16"],
    ),
    // fork :457-459: `io.is_write_vectored()` (copy.rs:12) is `Pin`'s blanket `&self` method (io.rs:32).
    graph_case!("rit_a_call_on_a_pinned_value_keeps_a_blanket_impls_ref_method_which_pin_answers_first", FILES;
        call_targets_on_line("src/copy.rs", 12) => ["Pin::is_write_vectored@src/io.rs:32"],
    ),
    // fork :461-465: `file.poll_flush(cx)` (copy.rs:16), `sleep.deadline()` (sleep.rs:14), `sleep.reset()` (15).
    graph_case!("rit_a_call_on_a_pinned_value_is_the_pinned_types_own_method", FILES;
        call_targets_on_line("src/copy.rs", 16) => ["File::poll_flush@src/file.rs:25"],
        call_targets_on_line("src/sleep.rs", 14) => ["Sleep::deadline@src/sleep.rs:8"],
        call_targets_on_line("src/sleep.rs", 15) => ["Sleep::reset@src/sleep.rs:6"],
    ),
    // fork :469-472: `self.in_scope()` (runtime.rs:17) and `self.into_route()` through `Box<Self>` (29).
    graph_case!("rit_a_call_through_self_rc_self_or_self_box_self_is_the_types_own_method", FILES;
        call_targets_on_line("src/runtime.rs", 17) => ["Runtime::in_scope@src/runtime.rs:13"],
        call_targets_on_line("src/runtime.rs", 29) => ["Route::into_route@src/runtime.rs:24"],
    ),
    // fork :474-476: `self.clone()` on `Rc<Self>` (runtime.rs:16) is `Rc`'s clone, not `Runtime`'s `impl Clone`.
    graph_case!("rit_a_call_through_self_rc_self_is_the_wrappers_own_clone_not_the_types", FILES;
        call_targets_on_line("src/runtime.rs", 16) => [],
    ),
    // fork :478-481: `(self.into_route)(state)` (erased.rs:7) is a field's call, no method; `self.into_route(state)` (11).
    graph_case!("rit_a_call_of_what_a_field_holds_is_no_method_and_a_call_of_the_method_is_its_type_s", FILES;
        call_targets_on_line("src/erased.rs", 7) => [],
        call_targets_on_line("src/erased.rs", 11) => ["MakeErased::into_route@src/erased.rs:6"],
    ),
    // fork :484-487: `self.len()` in `impl Measure for Grid` (measure.rs:9) reaches Grid's inherent `len` (grid.rs:6).
    graph_case!("rit_a_trait_impl_calling_its_own_name_on_self_hands_the_call_to_the_types_inherent_method", FILES;
        call_targets_on_line("src/measure.rs", 9) => ["Grid::len@src/grid.rs:6"],
    ),
    // fork :489-491: `self.wake()` in `impl WakerRef for Waker` (waker.rs:9): std's `Waker` has no project method.
    graph_case!("rit_a_trait_impl_calling_its_own_name_links_nothing_for_a_type_from_outside_the_project", FILES;
        call_targets_on_line("src/waker.rs", 9) => [],
    ),
    // fork :493-495: `self.poll(cx)` in `impl Future for Tester` (tester.rs:17) is `Tester::poll` (12) again.
    graph_case!("rit_a_trait_impl_calling_its_own_name_calls_itself_again_where_the_type_has_no_such_method", FILES;
        call_targets_on_line("src/tester.rs", 17) => ["Tester::poll@src/tester.rs:12"],
    ),
    // fork :499-502: `Arc::from_raw` (net.rs:12, wake.rs:8) is std's inherent function, not `impl Link for Arc<..>`'s.
    graph_case!("rit_std_inherent_arc_from_raw_stays_with_std_with_a_project_trait_in_scope", FILES;
        call_targets_on_line("src/net.rs", 12) => [],
        call_targets_on_line("src/wake.rs", 8) => [],
    ),
    // fork :504-507: `self.len()` in `Shape::area` for Grid (shape.rs:14) and `grid.len()` (19) are Grid's inherent `len`.
    graph_case!("rit_a_project_types_inherent_method_is_taken_over_its_trait_impls", FILES;
        call_targets_on_line("src/shape.rs", 14) => ["Grid::len@src/grid.rs:6"],
        call_targets_on_line("src/shape.rs", 19) => ["Grid::len@src/grid.rs:6"],
    ),
    // fork :510-513: `(self.ip, self.port).serialize(out)` (ser.rs:18) is a tuple's, not `impl Serialize for Path`.
    graph_case!("rit_a_rust_method_called_on_a_tuple_is_no_named_types", FILES;
        call_targets_on_line("src/ser.rs", 18) => [],
    ),
];

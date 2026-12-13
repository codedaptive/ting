//! Fork rust-as-mut-chains.test.ts (f2b04c92): a Rust call on what `.as_mut()` or `.as_ref()` hands back is a call on the
//! receiver's declared type as `as_mut` passes it on: `Pin<Box<T>>` re-pins `T`, `Box<T>` lends `T`, `Option<T>` stays
//! an `Option` (no project method), and pin-project's `#[pin]` fields project to `Pin<&mut T>`. The fork's `callsAt`
//! reads `qualifiedName@file:line` of the calls on a line (`Graph::call_targets_on_line`). Fixture as in the fork's
//! `beforeAll` (same files and line numbers); every case is ported, none deferred.

use crate::support::e2e::Graph;

include!("../fixtures/rust/as_mut_chains.rs");

pub(crate) const CASES: &[crate::Case] = &[
    // fork :211-214: `self.delay.as_mut().reset(at)` (12) and `self.delay.as_ref().deadline()` (16).
    graph_case!("rit_a_declared_pin_box_field_is_the_pointees_method", FILES;
        call_targets_on_line("src/interval.rs", 12) => ["Sleep::reset@src/sleep.rs:8"],
        call_targets_on_line("src/interval.rs", 16) => ["Sleep::deadline@src/sleep.rs:10"],
    ),
    // fork :216-218: `self.timer.as_mut().map(..)` on `Option<Sleep>` is `Option::map`; `GuardMut::map` is not it.
    graph_case!("rit_a_declared_option_field_is_the_options_own_no_project_method", FILES;
        call_targets_on_line("src/interval.rs", 20) => [],
    ),
    // fork :220-223: `Box<Sleep>` (line 11) and `NonNull<Sleep>` (line 22).
    graph_case!("rit_a_declared_box_or_nonnull_field_lends_its_pointees_method", FILES;
        call_targets_on_line("src/holder.rs", 11) => ["Sleep::deadline@src/sleep.rs:10"],
        call_targets_on_line("src/holder.rs", 22) => ["Sleep::deadline@src/sleep.rs:10"],
    ),
    // fork :225-227: `self.next.as_mut()?.deadline()` (26).
    graph_case!("rit_a_declared_option_through_question_mark_is_the_pointees_method", FILES;
        call_targets_on_line("src/holder.rs", 26) => ["Sleep::deadline@src/sleep.rs:10"],
    ),
    // fork :229-233: `#[pin] inner: W` (18, a type parameter: nothing), `#[pin] delay: Sleep` (19), `timer` (20).
    graph_case!("rit_a_pin_project_projected_field_is_the_fields_type_pinned_or_not", FILES;
        call_targets_on_line("src/projected.rs", 18) => [],
        call_targets_on_line("src/projected.rs", 19) => ["Sleep::reset@src/sleep.rs:8"],
        call_targets_on_line("src/projected.rs", 20) => [],
    ),
    // fork :236-240: `reader: Pin<&mut R>` with `R: Unpin` (line 6, nothing); `deadline: Pin<&mut Sleep>` (line 7).
    graph_case!("rit_a_value_declared_pin_mut_is_the_pointees_method_and_nothing_for_a_type_parameter", FILES;
        call_targets_on_line("src/copy.rs", 6) => [],
        call_targets_on_line("src/copy.rs", 7) => ["Sleep::deadline@src/sleep.rs:10"],
    ),
    // fork :243-247: `self.as_mut().step()` (13) is `Pump::step`; `self.as_mut().get_mut()` (14) is nothing.
    graph_case!("rit_a_self_as_mut_through_self_pin_mut_self_is_the_types_own_method_or_pins", FILES;
        call_targets_on_line("src/pump.rs", 13) => ["Pump::step@src/pump.rs:6"],
        call_targets_on_line("src/pump.rs", 14) => [],
    ),
];

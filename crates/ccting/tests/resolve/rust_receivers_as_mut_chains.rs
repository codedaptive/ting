// codechi:test zit
//! Fork rust-as-mut-chains.test.ts (f2b04c92): a Rust call on what `.as_mut()` or `.as_ref()` hands back is a call on the
//! receiver's declared type as `as_mut` passes it on: `Pin<Box<T>>` re-pins `T`, `Box<T>` lends `T`, `Option<T>` stays
//! an `Option` (no project method), and pin-project's `#[pin]` fields project to `Pin<&mut T>`. The fork's `callsAt`
//! reads `qualifiedName@file:line` of the calls on a line (`Graph::call_targets_on_line`). Fixture as in the fork's
//! `beforeAll` (same files and line numbers); every case is ported, none deferred.

use crate::support::e2e::Graph;

const FILES: &[(&str, &str)] = &[
    ("Cargo.toml", "[package]\nname = \"rt\"\nversion = \"0.1.0\"\n"),
    (
        "src/main.rs",
        "mod copy;\nmod decoys;\nmod holder;\nmod interval;\nmod projected;\nmod pump;\nmod sleep;\n\nfn main() {}\n",
    ),
    (
        "src/sleep.rs",
        r#"use std::pin::Pin;

pub struct Sleep {
    deadline: u64,
}

impl Sleep {
    pub fn reset(self: Pin<&mut Self>, deadline: u64) {}

    pub fn deadline(&self) -> u64 {
        self.deadline
    }
}
"#,
    ),
    // Methods by the names the calls below use, on types the calls never reach.
    (
        "src/decoys.rs",
        r#"use std::pin::Pin;

pub struct Writer;

impl Writer {
    pub fn start_seek(self: Pin<&mut Self>, pos: u64) {}
}

pub struct GuardMut;

impl GuardMut {
    pub fn map(self, f: u8) -> u8 {
        f
    }
}

pub struct Lines;

impl Lines {
    pub fn as_pin_mut(self: Pin<&mut Self>) {}
}
"#,
    ),
    // Fields declared `Pin<Box<T>>` and `Option<T>`.
    (
        "src/interval.rs",
        r#"use std::pin::Pin;

use crate::sleep::Sleep;

pub struct Interval {
    delay: Pin<Box<Sleep>>,
    timer: Option<Sleep>,
}

impl Interval {
    pub fn reset(&mut self, at: u64) {
        self.delay.as_mut().reset(at);
    }

    pub fn peek(&mut self) -> u64 {
        self.delay.as_ref().deadline()
    }

    pub fn stop(&mut self) {
        self.timer.as_mut().map(|_| ());
    }
}
"#,
    ),
    // Fields declared `Box<T>` and `NonNull<T>` lend the `T`; `?` takes an `Option`'s back out.
    (
        "src/holder.rs",
        r#"use std::ptr::NonNull;

use crate::sleep::Sleep;

pub struct Holder {
    inner: Box<Sleep>,
}

impl Holder {
    pub fn check(&mut self) -> u64 {
        self.inner.as_mut().deadline()
    }
}

pub struct Shared {
    entry: NonNull<Sleep>,
    next: Option<Sleep>,
}

impl Shared {
    pub unsafe fn when(&self) -> u64 {
        unsafe { self.entry.as_ref().deadline() }
    }

    pub fn upcoming(&mut self) -> Option<u64> {
        Some(self.next.as_mut()?.deadline())
    }
}
"#,
    ),
    // pin-project: a `#[pin]` field projects to `Pin<&mut T>`, another to `&mut T`.
    (
        "src/projected.rs",
        r#"use std::pin::Pin;

use crate::sleep::Sleep;

pin_project_lite::pin_project! {
    pub struct Timeout<W> {
        #[pin]
        inner: W,
        #[pin]
        delay: Sleep,
        timer: Option<Sleep>,
    }
}

impl<W> Timeout<W> {
    pub fn poll_seek(self: Pin<&mut Self>, pos: u64) {
        let mut me = self.project();
        me.inner.as_mut().start_seek(pos);
        me.delay.as_mut().reset(pos);
        me.timer.as_mut().as_pin_mut();
    }
}
"#,
    ),
    // Values declared `Pin<&mut …>`.
    (
        "src/copy.rs",
        r#"use std::pin::Pin;

use crate::sleep::Sleep;

pub fn read_some<R: Unpin>(mut reader: Pin<&mut R>, deadline: Pin<&mut Sleep>) -> u64 {
    reader.as_mut().start_seek(0);
    deadline.as_ref().deadline()
}
"#,
    ),
    // `self: Pin<&mut Self>`: `self.as_mut()` is that same `Pin`.
    (
        "src/pump.rs",
        r#"use std::pin::Pin;

pub struct Pump;

impl Pump {
    fn step(self: Pin<&mut Self>) {}

    fn get_mut(&mut self) -> u8 {
        0
    }

    pub fn run(mut self: Pin<&mut Self>) {
        self.as_mut().step();
        self.as_mut().get_mut();
    }
}
"#,
    ),
];

#[test]
fn rit_a_declared_pin_box_field_is_the_pointees_method() {
    // fork :211-214: `self.delay.as_mut().reset(at)` (12) and `self.delay.as_ref().deadline()` (16).
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/interval.rs", 12),
        ["Sleep::reset@src/sleep.rs:8"]
    );
    assert_eq!(
        g.call_targets_on_line("src/interval.rs", 16),
        ["Sleep::deadline@src/sleep.rs:10"]
    );
}

#[test]
fn rit_a_declared_option_field_is_the_options_own_no_project_method() {
    // fork :216-218: `self.timer.as_mut().map(..)` on `Option<Sleep>` is `Option::map`; `GuardMut::map` is not it.
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/interval.rs", 20),
        Vec::<String>::new()
    );
}

#[test]
fn rit_a_declared_box_or_nonnull_field_lends_its_pointees_method() {
    // fork :220-223: `Box<Sleep>` (line 11) and `NonNull<Sleep>` (line 22).
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/holder.rs", 11),
        ["Sleep::deadline@src/sleep.rs:10"]
    );
    assert_eq!(
        g.call_targets_on_line("src/holder.rs", 22),
        ["Sleep::deadline@src/sleep.rs:10"]
    );
}

#[test]
fn rit_a_declared_option_through_question_mark_is_the_pointees_method() {
    // fork :225-227: `self.next.as_mut()?.deadline()` (26).
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/holder.rs", 26),
        ["Sleep::deadline@src/sleep.rs:10"]
    );
}

#[test]
fn rit_a_pin_project_projected_field_is_the_fields_type_pinned_or_not() {
    // fork :229-233: `#[pin] inner: W` (18, a type parameter: nothing), `#[pin] delay: Sleep` (19), `timer` (20).
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/projected.rs", 18),
        Vec::<String>::new()
    );
    assert_eq!(
        g.call_targets_on_line("src/projected.rs", 19),
        ["Sleep::reset@src/sleep.rs:8"]
    );
    assert_eq!(
        g.call_targets_on_line("src/projected.rs", 20),
        Vec::<String>::new()
    );
}

#[test]
fn rit_a_value_declared_pin_mut_is_the_pointees_method_and_nothing_for_a_type_parameter() {
    // fork :236-240: `reader: Pin<&mut R>` with `R: Unpin` (line 6, nothing); `deadline: Pin<&mut Sleep>` (line 7).
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/copy.rs", 6),
        Vec::<String>::new()
    );
    assert_eq!(
        g.call_targets_on_line("src/copy.rs", 7),
        ["Sleep::deadline@src/sleep.rs:10"]
    );
}

#[test]
fn rit_a_self_as_mut_through_self_pin_mut_self_is_the_types_own_method_or_pins() {
    // fork :243-247: `self.as_mut().step()` (13) is `Pump::step`; `self.as_mut().get_mut()` (14) is nothing.
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/pump.rs", 13),
        ["Pump::step@src/pump.rs:6"]
    );
    assert_eq!(
        g.call_targets_on_line("src/pump.rs", 14),
        Vec::<String>::new()
    );
}

// codechi:test zit
//! Fork rust-wrapped-self-calls.test.ts (f2b04c92): a Rust method call reaches what Rust's method lookup picks. Through a
//! wrapper (`self: Pin<&mut Self>`, `self: Rc<Self>`, `read: Pin<&mut R>`) the wrapped type's own method taking `self`
//! that way comes first, then the wrapper's own, then the wrapped type's other methods; an inherent method comes before
//! a trait's of the same name; `(self.into_route)(state)` calls a field, not a method; a tuple has no named type's
//! method. Fixture copied from the fork's `beforeAll` (same files and lines). The fork's `callsAt` is
//! `Graph::call_targets_on_line`. Every fork case is ported; none is deferred.

use crate::support::e2e::Graph;

const FILES: &[(&str, &str)] = &[
    ("Cargo.toml", "[package]\nname = \"rt\"\nversion = \"0.1.0\"\n"),
    (
        "src/main.rs",
        "mod copy;\nmod cursor;\nmod erased;\nmod file;\nmod grid;\nmod io;\nmod link;\nmod measure;\nmod net;\nmod runtime;\nmod ser;\nmod shape;\nmod sleep;\nmod tester;\nmod wake;\nmod waker;\n\nfn main() {}\n",
    ),
    // A field holding a function, called through `self: Box<Self>`, beside a method of its name.
    (
        "src/erased.rs",
        r#"pub struct MakeErased {
    into_route: fn(u8) -> u8,
}

impl MakeErased {
    fn into_route(self: Box<Self>, state: u8) -> u8 {
        (self.into_route)(state)
    }

    fn call(self: Box<Self>, state: u8) -> u8 {
        self.into_route(state)
    }
}
"#,
    ),
    // A trait impl handing a call on to the type's own method of its name.
    (
        "src/waker.rs",
        r#"use std::task::Waker;

trait WakerRef {
    fn wake(self);
}

impl WakerRef for Waker {
    fn wake(self) {
        self.wake();
    }
}

impl WakerRef for &Waker {
    fn wake(self) {
        self.wake_by_ref();
    }
}
"#,
    ),
    (
        "src/measure.rs",
        r#"use crate::grid::Grid;

pub trait Measure {
    fn len(&self) -> usize;
}

impl Measure for Grid {
    fn len(&self) -> usize {
        self.len()
    }
}
"#,
    ),
    (
        "src/tester.rs",
        r#"use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

pub struct Tester {
    done: bool,
}

impl Future for Tester {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.done {
            return Poll::Ready(());
        }
        self.done = true;
        self.poll(cx)
    }
}
"#,
    ),
    (
        "src/io.rs",
        r#"use std::pin::Pin;
use std::task::{Context, Poll};

pub trait AsyncWrite {
    fn poll_write(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<usize>;
    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()>;
    fn poll_write_vectored(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<usize> {
        self.poll_write(cx, buf)
    }
    fn is_write_vectored(&self) -> bool {
        false
    }
}

pub trait AsyncRead {
    fn poll_read(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<usize>;
}

impl<P> AsyncWrite for Pin<P>
where
    P: std::ops::DerefMut,
    P::Target: AsyncWrite,
{
    fn poll_write(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<usize> {
        Poll::Ready(buf.len())
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        Poll::Ready(())
    }

    fn is_write_vectored(&self) -> bool {
        true
    }
}

impl<P> AsyncRead for Pin<P>
where
    P: std::ops::DerefMut,
    P::Target: AsyncRead,
{
    fn poll_read(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<usize> {
        Poll::Ready(0)
    }
}
"#,
    ),
    (
        "src/file.rs",
        r#"use std::pin::Pin;
use std::task::{Context, Poll};

use crate::io::AsyncWrite;

pub struct File {
    pending: usize,
}

impl File {
    pub fn get_mut(&mut self) -> &mut usize {
        &mut self.pending
    }

    fn complete(&mut self) -> usize {
        self.pending
    }
}

impl AsyncWrite for File {
    fn poll_write(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<usize> {
        Poll::Ready(buf.len())
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let _ = self.complete();
        let me = self.get_mut();
        Poll::Ready(())
    }

    fn poll_write_vectored(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<usize> {
        self.poll_flush(cx);
        Poll::Ready(0)
    }
}
"#,
    ),
    // Two impls of one trait for one outside type: each `self.poll_flush` is its own block's.
    (
        "src/cursor.rs",
        r#"use std::io::Cursor;
use std::pin::Pin;
use std::task::{Context, Poll};

use crate::io::AsyncWrite;

impl AsyncWrite for Cursor<Vec<u8>> {
    fn poll_write(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<usize> {
        self.poll_flush(cx);
        Poll::Ready(0)
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        Poll::Ready(())
    }
}

impl AsyncWrite for Cursor<Box<[u8]>> {
    fn poll_write(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<usize> {
        self.poll_flush(cx);
        Poll::Ready(0)
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        Poll::Ready(())
    }
}
"#,
    ),
    // Through a parameter declared `Pin<&mut …>`.
    (
        "src/copy.rs",
        r#"use std::pin::Pin;
use std::task::{Context, Poll};

use crate::file::File;
use crate::io::{AsyncRead, AsyncWrite};

pub fn read_some<R: AsyncRead + ?Sized>(read: Pin<&mut R>, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<usize> {
    read.poll_read(cx, buf)
}

pub fn vectored<T: AsyncWrite + ?Sized>(io: Pin<&mut T>) -> bool {
    io.is_write_vectored()
}

pub fn flush_file(file: Pin<&mut File>, cx: &mut Context<'_>) -> Poll<()> {
    file.poll_flush(cx)
}
"#,
    ),
    (
        "src/sleep.rs",
        r#"use std::pin::Pin;

pub struct Sleep;

impl Sleep {
    pub fn reset(self: Pin<&mut Self>) {}

    pub fn deadline(&self) -> u64 {
        0
    }
}

pub fn rearm(sleep: Pin<&mut Sleep>) -> u64 {
    let at = sleep.deadline();
    sleep.reset();
    at
}
"#,
    ),
    (
        "src/runtime.rs",
        r#"use std::rc::Rc;

#[derive(Debug)]
pub struct Runtime;

impl Clone for Runtime {
    fn clone(&self) -> Self {
        Runtime
    }
}

impl Runtime {
    fn in_scope(&self) {}

    pub fn handle_event(self: Rc<Self>) {
        let me = self.clone();
        self.in_scope();
    }
}

pub struct Route;

impl Route {
    fn into_route(self: Box<Self>) -> Route {
        *self
    }

    fn call(self: Box<Self>) -> Route {
        self.into_route()
    }
}
"#,
    ),
    (
        "src/link.rs",
        r#"use std::ptr::NonNull;

pub unsafe trait Link {
    type Target;
    unsafe fn from_raw(ptr: NonNull<Self::Target>) -> Self;
}
"#,
    ),
    (
        "src/net.rs",
        r#"use std::ptr::NonNull;
use std::sync::Arc;

use crate::link::Link;

pub struct ScheduledIo;

unsafe impl Link for Arc<ScheduledIo> {
    type Target = ScheduledIo;

    unsafe fn from_raw(ptr: NonNull<ScheduledIo>) -> Arc<ScheduledIo> {
        unsafe { Arc::from_raw(ptr.as_ptr() as *const _) }
    }
}
"#,
    ),
    (
        "src/wake.rs",
        r#"use std::ptr::NonNull;
use std::sync::Arc;

use crate::link::Link;
use crate::net::ScheduledIo;

pub unsafe fn wake(ptr: NonNull<ScheduledIo>) -> Arc<ScheduledIo> {
    unsafe { Arc::from_raw(ptr.as_ptr()) }
}
"#,
    ),
    // An inherent method and a trait's of one name: the inherent is the one called.
    (
        "src/grid.rs",
        r#"pub struct Grid {
    cells: Vec<u8>,
}

impl Grid {
    pub fn len(&self) -> usize {
        self.cells.len()
    }
}
"#,
    ),
    (
        "src/shape.rs",
        r#"use crate::grid::Grid;

pub trait Shape {
    fn len(&self) -> usize;
    fn area(&self) -> usize;
}

impl Shape for Grid {
    fn len(&self) -> usize {
        0
    }

    fn area(&self) -> usize {
        self.len()
    }
}

pub fn count(grid: &Grid) -> usize {
    grid.len()
}
"#,
    ),
    // A tuple's `serialize` is no named type's.
    (
        "src/ser.rs",
        r#"pub trait Serialize {
    fn serialize(&self, out: &mut String);
}

pub struct SocketAddr {
    ip: u32,
    port: u16,
}

impl Serialize for SocketAddr {
    fn serialize(&self, out: &mut String)
    where
        Self: Sized,
    {
        if out.is_empty() {
            out.push('[');
        } else {
            (self.ip, self.port).serialize(out)
        }
    }
}

impl Serialize for Path {
    fn serialize(&self, out: &mut String) {}
}

pub struct Path;
"#,
    ),
];

#[test]
fn rit_a_call_through_self_pin_mut_self_is_the_types_own_method_taking_self_that_way() {
    // fork :430-432: `self.poll_flush(cx)` (file.rs:32) is File's `poll_flush` (25), not the blanket `impl AsyncWrite for Pin<P>`.
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/file.rs", 32),
        ["File::poll_flush@src/file.rs:25"]
    );
}

#[test]
fn rit_a_call_through_self_pin_mut_self_in_a_trait_body_is_the_traits_method() {
    // fork :434-436: `self.poll_write(cx, buf)` in the trait's own provided body (io.rs:8).
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/io.rs", 8),
        ["AsyncWrite::poll_write@src/io.rs:5"]
    );
}

#[test]
fn rit_a_call_through_self_pin_mut_self_is_the_impl_blocks_own_method_when_one_type_has_several_impls()
{
    // fork :438-441: `Cursor<Vec<u8>>`'s impl (cursor.rs:9 -> 13) and `Cursor<Box<[u8]>>`'s (20 -> 24).
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/cursor.rs", 9),
        ["Cursor::poll_flush@src/cursor.rs:13"]
    );
    assert_eq!(
        g.call_targets_on_line("src/cursor.rs", 20),
        ["Cursor::poll_flush@src/cursor.rs:24"]
    );
}

#[test]
fn rit_a_call_through_self_pin_mut_self_is_pins_own_method_before_the_types_namesake() {
    // fork :443-445: `self.get_mut()` (file.rs:27) is `Pin::get_mut`, not File's inherent `get_mut` (line 11).
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/file.rs", 27),
        Vec::<String>::new()
    );
}

#[test]
fn rit_a_call_through_self_pin_mut_self_reaches_the_types_other_methods_through_it() {
    // fork :447-449: `self.complete()` (file.rs:26) reaches File's own private `complete` (15).
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/file.rs", 26),
        ["File::complete@src/file.rs:15"]
    );
}

#[test]
fn rit_a_call_on_a_value_declared_pin_mut_t_is_the_bounds_method_never_a_blanket_impls_self_pin_mut() {
    // fork :452-455: `read.poll_read(cx, buf)` (copy.rs:8) is `AsyncRead::poll_read` (io.rs:16).
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/copy.rs", 8),
        ["AsyncRead::poll_read@src/io.rs:16"]
    );
}

#[test]
fn rit_a_call_on_a_pinned_value_keeps_a_blanket_impls_ref_method_which_pin_answers_first() {
    // fork :457-459: `io.is_write_vectored()` (copy.rs:12) is `Pin`'s blanket `&self` method (io.rs:32).
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/copy.rs", 12),
        ["Pin::is_write_vectored@src/io.rs:32"]
    );
}

#[test]
fn rit_a_call_on_a_pinned_value_is_the_pinned_types_own_method() {
    // fork :461-465: `file.poll_flush(cx)` (copy.rs:16), `sleep.deadline()` (sleep.rs:14), `sleep.reset()` (15).
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/copy.rs", 16),
        ["File::poll_flush@src/file.rs:25"]
    );
    assert_eq!(
        g.call_targets_on_line("src/sleep.rs", 14),
        ["Sleep::deadline@src/sleep.rs:8"]
    );
    assert_eq!(
        g.call_targets_on_line("src/sleep.rs", 15),
        ["Sleep::reset@src/sleep.rs:6"]
    );
}

#[test]
fn rit_a_call_through_self_rc_self_or_self_box_self_is_the_types_own_method() {
    // fork :469-472: `self.in_scope()` (runtime.rs:17) and `self.into_route()` through `Box<Self>` (29).
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/runtime.rs", 17),
        ["Runtime::in_scope@src/runtime.rs:13"]
    );
    assert_eq!(
        g.call_targets_on_line("src/runtime.rs", 29),
        ["Route::into_route@src/runtime.rs:24"]
    );
}

#[test]
fn rit_a_call_through_self_rc_self_is_the_wrappers_own_clone_not_the_types() {
    // fork :474-476: `self.clone()` on `Rc<Self>` (runtime.rs:16) is `Rc`'s clone, not `Runtime`'s `impl Clone`.
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/runtime.rs", 16),
        Vec::<String>::new()
    );
}

#[test]
fn rit_a_call_of_what_a_field_holds_is_no_method_and_a_call_of_the_method_is_its_type_s() {
    // fork :478-481: `(self.into_route)(state)` (erased.rs:7) is a field's call, no method; `self.into_route(state)` (11).
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/erased.rs", 7),
        Vec::<String>::new()
    );
    assert_eq!(
        g.call_targets_on_line("src/erased.rs", 11),
        ["MakeErased::into_route@src/erased.rs:6"]
    );
}

#[test]
fn rit_a_trait_impl_calling_its_own_name_on_self_hands_the_call_to_the_types_inherent_method() {
    // fork :484-487: `self.len()` in `impl Measure for Grid` (measure.rs:9) reaches Grid's inherent `len` (grid.rs:6).
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/measure.rs", 9),
        ["Grid::len@src/grid.rs:6"]
    );
}

#[test]
fn rit_a_trait_impl_calling_its_own_name_links_nothing_for_a_type_from_outside_the_project() {
    // fork :489-491: `self.wake()` in `impl WakerRef for Waker` (waker.rs:9): std's `Waker` has no project method.
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/waker.rs", 9),
        Vec::<String>::new()
    );
}

#[test]
fn rit_a_trait_impl_calling_its_own_name_calls_itself_again_where_the_type_has_no_such_method() {
    // fork :493-495: `self.poll(cx)` in `impl Future for Tester` (tester.rs:17) is `Tester::poll` (12) again.
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/tester.rs", 17),
        ["Tester::poll@src/tester.rs:12"]
    );
}

#[test]
fn rit_std_inherent_arc_from_raw_stays_with_std_with_a_project_trait_in_scope() {
    // fork :499-502: `Arc::from_raw` (net.rs:12, wake.rs:8) is std's inherent function, not `impl Link for Arc<..>`'s.
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/net.rs", 12),
        Vec::<String>::new()
    );
    assert_eq!(
        g.call_targets_on_line("src/wake.rs", 8),
        Vec::<String>::new()
    );
}

#[test]
fn rit_a_project_types_inherent_method_is_taken_over_its_trait_impls() {
    // fork :504-507: `self.len()` in `Shape::area` for Grid (shape.rs:14) and `grid.len()` (19) are Grid's inherent `len`.
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/shape.rs", 14),
        ["Grid::len@src/grid.rs:6"]
    );
    assert_eq!(
        g.call_targets_on_line("src/shape.rs", 19),
        ["Grid::len@src/grid.rs:6"]
    );
}

#[test]
fn rit_a_rust_method_called_on_a_tuple_is_no_named_types() {
    // fork :510-513: `(self.ip, self.port).serialize(out)` (ser.rs:18) is a tuple's, not `impl Serialize for Path`.
    let g = Graph::index(FILES);
    assert_eq!(
        g.call_targets_on_line("src/ser.rs", 18),
        Vec::<String>::new()
    );
}

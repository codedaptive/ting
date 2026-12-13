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

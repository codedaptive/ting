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

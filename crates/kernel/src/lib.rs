//! Parsing kernel: mounts the upstream kernel subtree (`kernel/`) with native tree access for Rust and Python.

// The kernel's seven vendored grammars (kotlin, lua, scala, dart, swift, typescript, tsx) come compiled from the
// kernel-grammars crate.
// `kernel/src/langs.rs` declares and calls their functions itself; this line makes sure the crate is linked.
extern crate kernel_grammars;

/// First statement of every recursive walker function (see kernel/src/stack.rs): once the stack pointer is inside the
/// red zone, stop descending. Copied from upstream's `lib.rs`, where it is defined for these modules.
#[macro_export]
macro_rules! stack_guard {
    () => {
        if $crate::stack::exhausted() {
            return ::core::default::Default::default();
        }
    };
}

#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/buffers.rs"]
pub mod buffers;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/ccpp/mod.rs"]
pub mod ccpp;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/cfnptr.rs"]
pub mod cfnptr;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/col16_cache.rs"]
mod col16_cache;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/csharp.rs"]
pub mod csharp;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/dart.rs"]
pub mod dart;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/docstring.rs"]
pub mod docstring;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/go.rs"]
pub mod go;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/ids.rs"]
pub mod ids;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/java.rs"]
pub mod java;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/kotlin.rs"]
pub mod kotlin;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/langs.rs"]
pub mod langs;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/lua.rs"]
pub mod lua;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/parse_budget.rs"]
pub mod parse_budget;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/php.rs"]
pub mod php;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/python.rs"]
pub mod python;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/rlang.rs"]
pub mod rlang;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/ruby.rs"]
pub mod ruby;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/rustlang.rs"]
pub mod rustlang;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/scala.rs"]
pub mod scala;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/stack.rs"]
pub mod stack;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/swift.rs"]
pub mod swift;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/textutil.rs"]
pub mod textutil;
#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../../kernel/src/tsjs/mod.rs"]
pub mod tsjs;


//! Fork rust-type-scope.test.ts: external bare/imported paths never bind a project namesake; crate-local types and
//! inline test modules still resolve. Receiver inference is not needed to assert these reference targets.

use crate::support::e2e::Graph;
use ::shared_model::EdgeKind;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_external_imports_and_paths_do_not_capture_project_types_but_local_uses_still_resolve", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[package]\nname = \"app\"\n[dependencies]\nfutures = \"0.3\"\n"),
            ("src/lib.rs", "pub mod runtime; pub mod io; pub mod net;\n"),
            ("src/runtime/mod.rs", "pub mod context; pub mod task; pub mod driver;\n"),
            ("src/runtime/context.rs", "pub struct Context { pub depth: u8 }\n"),
            ("src/runtime/task/mod.rs", "pub type Result<T> = std::result::Result<T, ()>;\n"),
            ("src/io/mod.rs", "pub mod copy;\n"),
            ("src/io/copy.rs", "pub struct Error;\n"),
            ("src/net.rs", "use std::io;\nuse std::task::{Context, Poll};\npub fn poll_ready(cx: &mut Context<'_>) -> Poll<io::Result<()>> { Poll::Ready(Ok(())) }\npub fn fail() -> std::io::Error { std::io::Error::other(\"x\") }\n"),
            ("src/runtime/driver.rs", "use crate::runtime::context::Context;\npub fn enter(ctx: &Context) -> u8 { ctx.depth }\n"),
            ("tests/support/panic.rs", "pub fn test_panic() {}\n"),
            ("tests/io_panic.rs", "mod support { pub mod panic; }\nuse support::panic::test_panic;\nfn panics() { test_panic(); }\n"),
        ]);
        let targets: Vec<_> = g
            .out_of(|n| n.file_path == "src/net.rs", &[])
            .into_iter()
            .map(|(_, n)| n.file_path.as_str())
            .collect();
        for forbidden in [
            "src/runtime/context.rs",
            "src/runtime/task/mod.rs",
            "src/io/copy.rs",
        ] {
            assert!(!targets.contains(&forbidden), "{targets:?}");
        }
        assert_eq!(
            g.targets_of("src/runtime/driver.rs", "Context", &[EdgeKind::References]),
            ["src/runtime/context.rs@1"]
        );
        assert_eq!(
            g.targets_of("tests/io_panic.rs", "test_panic", &[EdgeKind::Calls]),
            ["tests/support/panic.rs@1"]
        );
    }),
];

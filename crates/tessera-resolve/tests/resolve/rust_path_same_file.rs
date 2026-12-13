//! Fork rust-path-same-file.test.ts: a path reaches the written module/type, not merely a namesake in the source
//! file. Inline module nesting follows braces, not indentation; dependency crates and std retain their identities.

use crate::support::e2e::Graph;
use crate::support::rust_e2e::kind_qn_at;

fn targets_on(g: &Graph, file: &str, line: u32, name: &str) -> Vec<String> {
    let mut out: Vec<_> = g
        .out_of(|n| n.file_path == file, &[])
        .into_iter()
        .filter(|(e, t)| e.line == Some(line) && t.name == name)
        .map(|(_, n)| kind_qn_at(n))
        .collect();
    out.sort();
    out.dedup();
    out
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_paths_do_not_mean_every_namesake_in_the_callers_file", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[package]\nname = \"rt\"\n[dependencies]\nmio = \"1\"\n"),
            ("src/lib.rs", "pub mod ast; pub mod error; pub mod exhaustiveness; pub mod interest; pub mod os_str; pub mod position;\n"),
            ("src/ast.rs", "pub enum Pattern { Int, Discard }\n"),
            ("src/exhaustiveness.rs", "use crate::ast;\npub enum Pattern { Variable }\npub fn check(pattern: &ast::Pattern) {}\npub fn own() -> Pattern { Pattern::Variable }\n"),
            ("src/error/mod.rs", "use std::{error, fmt, io};\npub type Result<T> = std::result::Result<T, Error>;\npub struct Error;\nimpl From<io::Error> for Error {\nfn from(e: io::Error) -> Self {\nError\n}\n}\nimpl fmt::Display for Error {\nfn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { Ok(()) }\n}\nimpl error::Error for Error {}\n"),
            ("src/interest.rs", "pub struct Interest;\nimpl Interest {\npub fn to_mio(self) -> mio::Interest { todo!() }\n}\n"),
            ("src/os_str.rs", "pub struct OsStr;\nimpl OsStr {\npub fn as_os_str(&self) -> &std::ffi::OsStr { todo!() }\n}\n"),
            ("src/position.rs", "pub enum Source { Record { first: bool } }\npub enum Builder { Record { fields: usize } }\npub fn source() -> Source { Source::Record { first: true } }\nmod inner { pub struct Cell; }\npub fn cell() -> inner::Cell { inner::Cell }\nmod flat {\npub struct Flat;\n}\npub fn flat() -> flat::Flat { flat::Flat }\nmod outer {\npub struct Shell;\npub mod deep {\npub struct Shell;\n}\n}\npub fn shell() -> outer::Shell { todo!() }\n"),
        ]);
        assert_eq!(
            targets_on(&g, "src/exhaustiveness.rs", 3, "Pattern"),
            ["enum Pattern src/ast.rs:1"]
        );
        assert_eq!(
            targets_on(&g, "src/exhaustiveness.rs", 4, "Pattern"),
            ["enum Pattern src/exhaustiveness.rs:2"]
        );
        assert!(targets_on(&g, "src/error/mod.rs", 5, "Error").is_empty());
        assert!(targets_on(&g, "src/error/mod.rs", 10, "Result").is_empty());
        assert!(targets_on(&g, "src/error/mod.rs", 12, "Error").is_empty());
        assert!(targets_on(&g, "src/interest.rs", 3, "Interest").is_empty());
        assert!(targets_on(&g, "src/os_str.rs", 3, "OsStr").is_empty());
        assert_eq!(
            targets_on(&g, "src/position.rs", 3, "Record"),
            ["enum_member Source::Record src/position.rs:1"]
        );
        assert_eq!(
            targets_on(&g, "src/position.rs", 5, "Cell"),
            ["struct Cell src/position.rs:4"]
        );
        assert_eq!(
            targets_on(&g, "src/position.rs", 9, "Flat"),
            ["struct Flat src/position.rs:7"]
        );
        assert_eq!(
            targets_on(&g, "src/position.rs", 16, "Shell"),
            ["struct Shell src/position.rs:11"]
        );
    }),
    ("rit_a_use_bound_module_path_reaches_its_crate_not_another_crates_same_named_module", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[workspace]\nmembers = [\"rt\", \"rt-test\"]\n"),
            ("rt/Cargo.toml", "[package]\nname = \"rt\"\n[dev-dependencies]\nrt-test = { path = \"../rt-test\" }\n"),
            ("rt/src/lib.rs", "pub mod runtime;\n"),
            ("rt/src/runtime/mod.rs", "pub mod io; pub mod signal;\n"),
            ("rt/src/runtime/io/mod.rs", "pub struct Handle;\n"),
            ("rt/src/runtime/signal.rs", "use crate::runtime::io;\npub struct Handle;\npub fn new(io_handle: &io::Handle) -> Handle { Handle }\n"),
            ("rt-test/Cargo.toml", "[package]\nname = \"rt-test\"\n[dependencies]\nrt = { path = \"../rt\" }\n"),
            ("rt-test/src/lib.rs", "pub mod io;\n"),
            ("rt-test/src/io.rs", "pub struct Handle;\n"),
        ]);
        assert_eq!(
            targets_on(&g, "rt/src/runtime/signal.rs", 3, "Handle"),
            [
                "struct Handle rt/src/runtime/io/mod.rs:1",
                "struct Handle rt/src/runtime/signal.rs:2"
            ]
        );
    }),
];

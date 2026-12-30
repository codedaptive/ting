// codechi:test zit
//! Fork rust-self-path-calls.test.ts (f2b04c92): a Rust `Self::x(...)` call is `x` of the type `Self` is where it is
//! written: `Self::new(..)` in `impl Error` is `Error::new`, `Self::Text(..)` in `impl Message` its variant, and in a
//! trait's own body the trait's method. `Self` as `Box<T>` names no project type, and a trait impl's `local_addr`
//! reaches the type's own inherent `local_addr`, never the outside type's std method. Fixture as in the fork's
//! `beforeAll`; the fork's `callsFrom(file, fn, line?)` is `Graph::calls_at` or `Graph::calls_at_start`.

use crate::support::e2e::Graph;

const FILES: &[(&str, &str)] = &[
    ("Cargo.toml", "[package]\nname = \"cli\"\nversion = \"0.1.0\"\n"),
    (
        "src/main.rs",
        "mod android;\nmod bound;\nmod config;\nmod error;\nmod frame;\nmod listener;\nmod message;\nmod parse;\nmod parser;\nmod store;\nmod workspace;\n\nfn main() {}\n",
    ),
    (
        "src/error.rs",
        r#"pub struct Error {
    kind: u8,
}

impl Error {
    pub fn new(kind: u8) -> Self {
        Error { kind }
    }

    pub fn io() -> Self {
        Self::new(1)
    }
}
"#,
    ),
    (
        "src/config.rs",
        r#"use crate::store::Store;

pub struct Config;

impl Config {
    pub fn new() -> Self {
        Config
    }
}

impl Store for Config {
    fn open() -> Self {
        Self::new()
    }
}
"#,
    ),
    (
        "src/store.rs",
        r#"pub trait Store {
    fn open() -> Self;

    fn open_default() -> Self
    where
        Self: Sized,
    {
        Self::open()
    }
}

pub fn open() {}
"#,
    ),
    (
        "src/message.rs",
        r#"pub enum Message {
    Text(String),
    Binary(Vec<u8>),
}

impl Message {
    pub fn text(s: &str) -> Self {
        Self::Text(s.to_string())
    }
}
"#,
    ),
    ("src/frame.rs", "pub enum Frame {\n    Text(String),\n}\n"),
    (
        "src/workspace.rs",
        r#"pub struct Workspace;

impl Workspace {
    pub fn current() -> Workspace {
        Workspace
    }

    pub fn reload() -> Workspace {
        Self::current()
    }

    pub fn depth(n: u32) -> u32 {
        if n == 0 { 0 } else { Self::depth(n - 1) + 1 }
    }
}
"#,
    ),
    (
        "src/android.rs",
        "pub struct AndroidTools;\n\nimpl AndroidTools {\n    pub fn current() -> Option<AndroidTools> {\n        None\n    }\n}\n",
    ),
    // `Self` is `Box<T>`: `Self::new` is `Box::new`, from outside the project, not the `new` of a struct that shares
    // the trait's name.
    (
        "src/parse.rs",
        r#"pub trait Parser {
    fn parse() -> Self;
}

impl<T: Parser> Parser for Box<T> {
    fn parse() -> Self {
        Self::new(T::parse())
    }
}
"#,
    ),
    (
        "src/parser.rs",
        "pub struct Parser;\n\nimpl Parser {\n    pub fn new() -> Self {\n        Parser\n    }\n}\n",
    ),
    // An outside type's own `local_addr` is std's: nothing the index holds.
    (
        "src/bound.rs",
        r#"use std::net::{SocketAddr, TcpListener};

pub trait Bound {
    fn local_addr(&self) -> std::io::Result<SocketAddr>;
}

impl Bound for TcpListener {
    fn local_addr(&self) -> std::io::Result<SocketAddr> {
        Self::local_addr(self)
    }
}
"#,
    ),
    // A trait impl's method handing on to the type's own function of its name.
    (
        "src/listener.rs",
        r#"pub trait Listener {
    fn local_addr(&self) -> u16;
}

pub struct TcpListener;

impl TcpListener {
    pub fn local_addr(&self) -> u16 {
        0
    }
}

impl Listener for TcpListener {
    fn local_addr(&self) -> u16 {
        Self::local_addr(self)
    }
}
"#,
    ),
];

#[test]
fn rit_a_self_path_call_is_the_impl_types_own_function_whatever_else_shares_its_name() {
    // fork :184-189: `Self::new(1)` in `Error::io` (error.rs:6); `Self::current()` in `reload` (workspace.rs:4);
    // the recursion `Self::depth(n - 1)` in the type's own impl (workspace.rs:12).
    let g = Graph::index(FILES);
    assert_eq!(g.calls_at("src/error.rs", "io"), ["src/error.rs@6"]);
    assert_eq!(
        g.calls_at("src/workspace.rs", "reload"),
        ["src/workspace.rs@4"]
    );
    assert_eq!(
        g.calls_at("src/workspace.rs", "depth"),
        ["src/workspace.rs@12"]
    );
}

#[test]
fn rit_a_self_path_call_is_its_variant_for_a_tuple_variant_built_through_self() {
    // fork :191-193: `Self::Text(s.to_string())` in `Message::text` (message.rs:2).
    let g = Graph::index(FILES);
    assert_eq!(g.calls_at("src/message.rs", "text"), ["src/message.rs@2"]);
}

#[test]
fn rit_a_self_path_call_is_the_types_own_in_a_trait_impl_and_the_traits_in_the_traits_own_body() {
    // fork :195-198: `Self::new()` in `impl Store for Config` is `Config::new` (config.rs:6); `Self::open()` in the
    // trait's provided `open_default` is the trait's own `open` (store.rs:2).
    let g = Graph::index(FILES);
    assert_eq!(g.calls_at("src/config.rs", "open"), ["src/config.rs@6"]);
    assert_eq!(
        g.calls_at("src/store.rs", "open_default"),
        ["src/store.rs@2"]
    );
}

#[test]
fn rit_a_self_path_call_is_never_another_types_that_shares_the_traits_name() {
    // fork :200-202: `Self::new(T::parse())` on `Box<T>` names Box's `new`, not `parser.rs`'s `Parser::new`.
    let g = Graph::index(FILES);
    let in_parser: Vec<String> = g
        .calls_at("src/parse.rs", "parse")
        .into_iter()
        .filter(|t| t.starts_with("src/parser.rs"))
        .collect();
    assert_eq!(in_parser, Vec::<String>::new());
}

#[test]
fn rit_a_self_path_call_is_the_types_own_function_first_never_the_trait_method_it_is_written_in() {
    // fork :204-208: the trait impl's `local_addr` (listener.rs:14) calls the type's own `local_addr` (line 8), and
    // `bound.rs`'s impl (line 8) names std's, so nothing.
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at_start("src/listener.rs", "local_addr", 14),
        ["src/listener.rs@8"]
    );
    assert_eq!(
        g.calls_at_start("src/bound.rs", "local_addr", 8),
        Vec::<String>::new()
    );
}

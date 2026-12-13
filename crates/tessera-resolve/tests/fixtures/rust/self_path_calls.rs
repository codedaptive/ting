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

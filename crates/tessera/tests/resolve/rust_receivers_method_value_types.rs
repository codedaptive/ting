// codechi:test zit
//! Fork rust-method-value-types.test.ts (f2b04c92): a Rust local bound to a method call's value has the type the method it
//! reaches returns, read from that method's signature, so a call on the local reaches that type's method. `?` takes
//! the `Ok` type out of a returned `Result`; `.await` hands out an `async fn`'s return type or an `impl Future`'s
//! `Output`; a turbofish gives the method's own type parameter; a trait's provided method returning `Self` is the
//! receiver's own type. Fixture as in the fork's `beforeAll`. The fork's `callsFrom` is `Graph::calls_at`. All ten fork
//! cases are ported.

use crate::support::e2e::Graph;

const FILES: &[(&str, &str)] = &[
    ("Cargo.toml", "[package]\nname = \"app\"\nversion = \"0.1.0\"\n"),
    (
        "src/main.rs",
        "mod app;\nmod codec;\nmod ext;\nmod net;\nmod other;\nmod printer;\nmod widget;\n\nfn main() {}\n",
    ),
    (
        "src/ext.rs",
        r#"pub trait Extension {}

pub struct Completer;

impl Extension for Completer {}

impl Completer {
    pub fn complete_at(&self) {}
}

pub struct Arg;

impl Arg {
    pub fn get<T: Extension>(&self) -> Option<&T> {
        None
    }
}
"#,
    ),
    (
        "src/codec.rs",
        r#"pub trait Encoder<Item> {
    fn encode(&mut self, item: Item);
}

pub struct Codec;
pub struct Frame;

impl Encoder<Frame> for Codec {
    fn encode(&mut self, item: Frame) {}
}

impl Encoder<String> for Codec {
    fn encode(&mut self, item: String) {}
}
"#,
    ),
    (
        "src/printer.rs",
        r#"pub trait WriteColor {}

pub struct Standard<W> {
    wtr: W,
}

impl<W: WriteColor> Standard<W> {
    pub fn sink(&self) {}
}

pub struct StandardBuilder;

impl StandardBuilder {
    pub fn build<W: WriteColor>(&self, wtr: W) -> Standard<W> {
        Standard { wtr }
    }
}

pub struct NoColor;

impl WriteColor for NoColor {}
"#,
    ),
    (
        "src/widget.rs",
        r#"pub trait Configure {
    fn configured(self) -> Self
    where
        Self: Sized,
    {
        self
    }
}

pub struct Widget;

impl Configure for Widget {}

impl Widget {
    pub fn draw(&self) {}
}
"#,
    ),
    (
        "src/net.rs",
        r#"pub struct Builder {
    port: u16,
}

impl Builder {
    pub fn new() -> Self {
        Builder { port: 0 }
    }
    pub fn port(self, port: u16) -> Self {
        Builder { port }
    }
    pub fn build(self) -> Server {
        Server
    }
}

pub struct Server;

impl Server {
    pub fn run(&self) {}
    fn state(&self) -> State {
        State
    }
    pub fn tick(&self) {
        let st = self.state();
        st.advance();
    }
}

pub struct State;

impl State {
    pub fn advance(&self) {}
}

pub struct Config;

impl Config {
    pub fn load(&self) -> Result<Settings, String> {
        Ok(Settings)
    }
}

pub struct Settings;

impl Settings {
    pub fn apply(&self) {}
}

pub struct Client;

impl Client {
    pub async fn connect(&self) -> Conn {
        Conn
    }
    pub fn fetch(&self) -> impl std::future::Future<Output = Conn> {
        async { Conn }
    }
}

pub struct Conn;

impl Conn {
    pub fn send(&self) {}
}
"#,
    ),
    (
        "src/other.rs",
        r#"pub struct Other;

impl Other {
    pub fn run(&self) {}
    pub fn advance(&self) {}
    pub fn apply(&self) {}
    pub fn send(&self) {}
    pub fn build(&self) -> Other {
        Other
    }
    pub async fn connect(&self) -> Other {
        Other
    }
    pub fn fetch(&self) -> Other {
        Other
    }
}
"#,
    ),
    (
        "src/app.rs",
        r#"use crate::net::{Builder, Client, Config};

pub fn start() {
    let b = Builder::new();
    let server = b.port(80).build();
    server.run();
}

pub fn setup(cfg: Config) -> Result<(), String> {
    let s = cfg.load()?;
    s.apply();
    Ok(())
}

pub async fn talk(c: Client) {
    let conn = c.connect().await;
    conn.send();
}

pub async fn fetched(c: Client) {
    let conn = c.fetch().await;
    conn.send();
}

// Same-file namesakes, which a guess by name alone prefers.
pub struct Decoy;

impl Decoy {
    pub fn run(&self) {}
    pub fn apply(&self) {}
    pub fn send(&self) {}
    pub fn complete_at(&self) {}
    pub fn draw(&self) {}
    pub fn sink(&self) {}
}

pub fn print(b: crate::printer::StandardBuilder) {
    let printer = b.build(crate::printer::NoColor);
    printer.sink();
}

pub fn complete(arg: crate::ext::Arg) {
    if let Some(completer) = arg.get::<crate::ext::Completer>() {
        completer.complete_at();
    }
}

pub fn encode_frame(mut codec: crate::codec::Codec) {
    use crate::codec::Encoder;
    codec.encode(crate::codec::Frame);
    codec.encode(String::new());
}

pub fn show(w: crate::widget::Widget) {
    use crate::widget::Configure;
    let w2 = w.configured();
    w2.draw();
}
"#,
    ),
];

#[test]
fn rit_a_local_has_the_type_a_builder_chains_last_method_returns() {
    // fork :290-297: `server.run()` is `Server::run` (net.rs:20), not `Decoy::run` (app.rs:29) or `Other::run` (other.rs:4).
    let g = Graph::index(FILES);
    let calls = g.calls_at("src/app.rs", "start");
    assert!(calls.contains(&"src/net.rs@20".to_string()), "{calls:?}");
    assert!(!calls.contains(&"src/app.rs@29".to_string()), "{calls:?}");
    assert!(!calls.contains(&"src/other.rs@4".to_string()), "{calls:?}");
}

#[test]
fn rit_a_local_has_the_type_that_takes_out_of_a_returned_result() {
    // fork :299-301: `let s = cfg.load()?;` gives `Settings`, so `s.apply()` is `Settings::apply` (net.rs:47).
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/app.rs", "setup"),
        ["src/net.rs@39", "src/net.rs@47"]
    );
}

#[test]
fn rit_a_local_has_the_type_an_awaited_async_fn_returns() {
    // fork :303-305: `c.connect().await` is `Conn`, so `conn.send()` is `Conn::send` (net.rs:64).
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/app.rs", "talk"),
        ["src/net.rs@53", "src/net.rs@64"]
    );
}

#[test]
fn rit_a_local_has_the_output_of_an_awaited_impl_future() {
    // fork :307-309: `c.fetch().await` on `impl Future<Output = Conn>` is `Conn`.
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/app.rs", "fetched"),
        ["src/net.rs@56", "src/net.rs@64"]
    );
}

#[test]
fn rit_a_local_has_the_type_a_self_method_returns() {
    // fork :311-313: `let st = self.state();` (`fn state(&self) -> State`), so `st.advance()` is `State::advance`.
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/net.rs", "tick"),
        ["src/net.rs@21", "src/net.rs@33"]
    );
}

#[test]
fn rit_a_local_has_the_type_the_calls_turbofish_gives_the_methods_own_type_parameter() {
    // fork :315-322: `arg.get::<Completer>()` gives `Option<&Completer>`, so `completer.complete_at()` is
    // `Completer::complete_at` (ext.rs:8), not `Decoy::complete_at` (app.rs:32). The extractor writes the turbofish
    // call's `refName` as `arg.get::<crate::ext::Completer>`, which the strategy reads.
    let g = Graph::index(FILES);
    let calls = g.calls_at("src/app.rs", "complete");
    assert!(calls.contains(&"src/ext.rs@8".to_string()), "{calls:?}");
    assert!(!calls.contains(&"src/app.rs@32".to_string()), "{calls:?}");
}

#[test]
fn rit_a_local_has_the_type_the_return_types_head_names_whatever_generic_it_carries() {
    // fork :324-327: `build<W: WriteColor>(..) -> Standard<W>`, so `printer.sink()` is `Standard::sink` (printer.rs:8).
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/app.rs", "print"),
        ["src/printer.rs@14", "src/printer.rs@8"]
    );
}

#[test]
fn rit_a_local_has_the_receivers_own_type_where_a_trait_provided_method_returns_self() {
    // fork :329-331: `w.configured()` (a provided `-> Self` method of `Configure`) is a `Widget`, so `w2.draw()` is
    // `Widget::draw` (widget.rs:15).
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/app.rs", "show"),
        ["src/widget.rs@15", "src/widget.rs@2"]
    );
}

#[test]
fn rit_a_call_on_a_type_with_two_impls_of_one_trait_is_the_impl_whose_trait_argument_is_the_arguments_type(
) {
    // fork :334-337: `codec.encode(Frame)` is the `Encoder<Frame>` impl (codec.rs:9); `encode(String::new())` the
    // `Encoder<String>` one (codec.rs:13).
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/app.rs", "encode_frame"),
        ["src/codec.rs@13", "src/codec.rs@9"]
    );
}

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

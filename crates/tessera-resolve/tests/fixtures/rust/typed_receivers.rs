const FILES: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nnetlib = \"1\"\n",
    ),
    (
        "src/main.rs",
        r#"mod app;
mod ast;
mod canvas;
mod cli;
mod complete;
mod disk;
mod doc;
mod doc_use;
mod fallback;
mod flags;
mod form;
mod http;
mod io;
mod layer;
mod listener;
mod net;
mod once;
mod overrides;
mod paint;
mod plan;
mod render;
mod report;
mod request;
mod runner;
mod sched;
mod serve;
mod server;
mod settings;
mod shadow;
mod start;
mod store;
mod sync;
mod use_app;
mod use_net;
mod use_sync;
mod widget;
mod work;

fn main() {}
"#,
    ),
    (
        "src/once.rs",
        r#"use std::sync::Arc;

pub struct SetOnce;

impl SetOnce {
    pub fn new() -> Self {
        SetOnce
    }

    pub fn set(&self, v: u8) {}
}

pub fn fill() {
    let once = Arc::new(SetOnce::new());
    once.set(1);
}
"#,
    ),
    (
        "src/form.rs",
        r#"use std::rc::Rc;

pub struct FormData;
impl FormData {
    pub fn downcast(&self) -> Option<&u8> {
        None
    }
}

pub fn get(data: Rc<FormData>) {
    data.downcast();
}
"#,
    ),
    (
        "src/sched.rs",
        r#"use std::sync::Arc;

pub trait Schedule {
    fn schedule(&self, task: u32);
}

pub struct Handle;

impl Handle {
    pub fn spawn(&self) {}
}

impl Schedule for Arc<Handle> {
    fn schedule(&self, task: u32) {}
}

pub fn run(handle: Arc<Handle>) {
    handle.schedule(1);
    handle.spawn();
}
"#,
    ),
    (
        "src/flags.rs",
        r#"pub struct ContextSeparator;
impl ContextSeparator {
    pub fn into_bytes(self) {}
}
pub struct FieldSeparator;
impl FieldSeparator {
    pub fn into_bytes(self) {}
}

pub fn context() {
    use crate::flags::ContextSeparator as Separator;
    let bytes = |sep: Separator| sep.into_bytes();
}

pub fn field() {
    use crate::flags::FieldSeparator as Separator;
    let bytes = |sep: Separator| sep.into_bytes();
}
"#,
    ),
    (
        "src/doc.rs",
        r#"pub trait Documentable {
    fn to_doc(self) -> u8;
}

impl Documentable for netlib::EcoString {
    fn to_doc(self) -> u8 {
        0
    }
}

impl Documentable for &netlib::EcoString {
    fn to_doc(self) -> u8 {
        1
    }
}
"#,
    ),
    (
        "src/doc_use.rs",
        r#"use crate::doc::Documentable;
use netlib::EcoString;

pub fn by_ref(string: &EcoString) {
    string.to_doc();
}

pub fn by_value(string: EcoString) {
    string.to_doc();
}
"#,
    ),
    (
        "src/runner.rs",
        r#"pub enum Outcome {
    Ignore { note: Option<String> },
    Rebuild,
}

impl Outcome {
    pub fn escalate(self, other: Outcome) -> Outcome {
        other
    }
}

pub fn decide() {
    let mut result = Outcome::Ignore { note: None };
    result = result.escalate(Outcome::Rebuild);
}
"#,
    ),
    (
        "src/plan.rs",
        r#"pub struct Plan;

impl Plan {
    pub fn escalate(&self) {}
}
"#,
    ),
    (
        "src/ast.rs",
        r#"pub struct Statement<T> {
    pub value: T,
}

pub type TypedStatement = Statement<u32>;
pub type UntypedStatement = Statement<String>;

impl TypedStatement {
    pub fn location(&self) {}
}

impl UntypedStatement {
    pub fn location(&self) {}
}

pub fn visit(statement: &TypedStatement) {
    statement.location();
}

impl TypedStatement {
    pub fn type_(&self) {}
}

pub enum Node<T> {
    Leaf(Statement<T>),
}

pub fn typed(node: &Node<u32>) {
    match node {
        Node::Leaf(statement) => statement.type_(),
    }
}
"#,
    ),
    (
        "src/io.rs",
        r#"pub trait HttpClient {
    fn send(&self);
}
"#,
    ),
    (
        "src/http.rs",
        r#"pub struct HttpClient;

impl HttpClient {
    pub fn new() -> Self {
        HttpClient
    }
}

impl crate::io::HttpClient for HttpClient {
    fn send(&self) {}
}

pub fn fetch() {
    let http = HttpClient::new();
    http.send();
}
"#,
    ),
    (
        "src/sync/mod.rs",
        "pub mod batch;\npub mod semaphore;\n\npub use semaphore::Semaphore;\n",
    ),
    (
        "src/sync/semaphore.rs",
        r#"pub struct Semaphore;

impl Semaphore {
    pub fn new() -> Self {
        Semaphore
    }

    pub fn try_acquire_owned(&self) {}
}
"#,
    ),
    (
        "src/sync/batch.rs",
        r#"pub struct Semaphore;

impl Semaphore {
    pub fn new() -> Self {
        Semaphore
    }
}
"#,
    ),
    (
        "src/use_sync.rs",
        r#"use std::sync::Arc;

use crate::sync::Semaphore;

pub fn take() {
    let sem = Arc::new(Semaphore::new());
    sem.try_acquire_owned();
}
"#,
    ),
    (
        "src/listener.rs",
        r#"pub trait Listener {
    fn local_addr(&self) -> u16;
}

impl Listener for netlib::TcpListener {
    fn local_addr(&self) -> u16 {
        Self::local_addr(self)
    }
}
"#,
    ),
    (
        "src/serve.rs",
        r#"use crate::listener::Listener;
use netlib::TcpListener;

pub fn addr(listener: TcpListener) {
    listener.local_addr();
}
"#,
    ),
    (
        "src/complete.rs",
        r#"pub struct ScratchRuntime;

impl netlib::Runtime for ScratchRuntime {
    fn complete(&self) {}
}

pub fn load_runtime() -> Box<dyn netlib::Runtime> {
    Box::new(ScratchRuntime)
}

pub fn check() {
    let runtime = load_runtime();
    runtime.complete();
}
"#,
    ),
    (
        "src/cli.rs",
        r#"use crate::overrides::Overrides;

pub enum Commands {
    Build(Overrides<BuildArgs>),
    Tools(Tools),
}

pub enum Tools {
    Assets(AssetsArgs),
}

pub struct BuildArgs;

pub struct AssetsArgs;

impl AssetsArgs {
    pub fn run(self) {}
}

pub fn dispatch(args: Commands) {
    match args {
        Commands::Build(opts) => opts.build(),
        Commands::Tools(Tools::Assets(opts)) => opts.run(),
    }
}
"#,
    ),
    (
        "src/overrides.rs",
        r#"use crate::cli::BuildArgs;

pub struct Overrides<T> {
    pub inner: T,
}

impl Overrides<BuildArgs> {
    pub fn build(self) {}
}
"#,
    ),
    (
        "src/request.rs",
        r#"pub struct BuildRequest;

impl BuildRequest {
    pub fn build(&self) {}
}
"#,
    ),
    (
        "src/server.rs",
        r#"pub struct Server;

impl Server {
    pub fn new() -> Self {
        Server
    }

    pub fn run(&self) {}
}
"#,
    ),
    (
        "src/work.rs",
        r#"pub struct Worker;

impl Worker {
    pub fn run(&self) {}
}
"#,
    ),
    (
        "src/start.rs",
        r#"use std::rc::Rc;
use std::sync::Arc;

use crate::server::Server;
use crate::work::Worker;

pub fn shared(server: Arc<Server>) {
    server.run();
}

pub fn boxed(worker: Box<Worker>) {
    worker.run();
}

pub fn counted(worker: &mut Rc<Worker>) {
    worker.run();
}

pub fn borrowed<'a>(srv: &'a Server) {
    srv.run();
}

pub fn pathed(w: crate::work::Worker) {
    w.run();
}

pub fn built() {
    let srv = Arc::new(Server::new());
    srv.run();
}

pub fn annotated() {
    let srv: Rc<Server> = Rc::new(Server::new());
    srv.run();
}
"#,
    ),
    ("src/app/mod.rs", "pub mod config;\n"),
    (
        "src/app/config.rs",
        r#"pub struct Config;

impl Config {
    pub fn load(&self) {}
}
"#,
    ),
    ("src/net/mod.rs", "pub mod config;\n"),
    (
        "src/net/config.rs",
        r#"pub struct Config;

impl Config {
    pub fn load(&self) {}
}
"#,
    ),
    (
        "src/use_app.rs",
        r#"use crate::app::config::Config;

pub fn read(cfg: Config) {
    cfg.load();
}
"#,
    ),
    (
        "src/use_net.rs",
        r#"use crate::net::config::Config;

pub fn read(cfg: &Config) {
    cfg.load();
}
"#,
    ),
    (
        "src/render.rs",
        r#"pub trait Render {
    fn draw(&self);

    fn describe(&self) -> String {
        String::new()
    }
}
"#,
    ),
    (
        "src/paint.rs",
        r#"pub trait Paint {
    fn draw(&self);
}
"#,
    ),
    (
        "src/widget.rs",
        r#"use crate::paint::Paint;
use crate::render::Render;

pub struct Widget;

impl Paint for Widget {
    fn draw(&self) {}
}

impl Render for Widget {
    fn draw(&self) {}
}
"#,
    ),
    (
        "src/report.rs",
        r#"pub struct Report;

impl Report {
    pub fn describe(&self) -> String {
        String::new()
    }
}
"#,
    ),
    (
        "src/canvas.rs",
        r#"use crate::render::Render;
use crate::widget::Widget;

pub fn show(widget: &Widget) {
    widget.draw();
    widget.describe();
}

pub fn paint_all(r: impl Render, d: &dyn Render, b: Box<dyn Render>) {
    r.describe();
    d.describe();
    b.describe();
}
"#,
    ),
    (
        "src/store.rs",
        r#"pub struct Store;

impl Store {
    pub fn sync_all(&self) {}
}
"#,
    ),
    (
        "src/disk.rs",
        r#"pub fn persist(file: std::fs::File) {
    file.sync_all();
}
"#,
    ),
    (
        "src/shadow.rs",
        r#"use crate::server::Server;
use crate::work::Worker;

fn spare() -> Option<Worker> {
    None
}

pub fn shadowed(srv: Server) {
    if let Some(srv) = spare() {
        srv.run();
    }
}
"#,
    ),
    (
        "src/settings.rs",
        r#"pub struct Settings;

impl Settings {
    pub fn combine(&self) {}

    pub fn merge(&self, other: &Self) {
        other.combine();
    }
}
"#,
    ),
    (
        "src/layer.rs",
        r#"pub struct Layer;

impl Layer {
    pub fn combine(&self) {}
}
"#,
    ),
    (
        "src/fallback.rs",
        r#"pub struct Engine;

impl Engine {
    pub fn ignite(&self) {}
}

fn engine() -> Engine {
    Engine
}

pub fn go() {
    let e = engine();
    e.ignite();
}
"#,
    ),
];

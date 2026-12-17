// codechi:test zit
//! Fork rust-typed-receivers.test.ts (f2b04c92): a Rust method call on a declared local or parameter is a method of the
//! type that name is declared with where the call is. Fixture copied from the fork's `beforeAll` (one project, same
//! file names and line numbers). Case map (fork `it` number, line):
//! 1 match arm variant (626) · 2 &/Box/Rc/Arc (632) · 3 path type and let value (639) · 4 use-named type (645) ·
//! 5 trait impl in scope (650) · 6 impl/dyn Trait (654) · 7 Self (658) · 8 external type (662) · 9 shadowed binding (666) ·
//! 10 name-strategy fallback (670): ported further down (the `u3_` tests after the note in this file) ·
//! 11 struct variant literal (677) · 12 type alias impl (681) · 13 impl over trait declaration (688) ·
//! 14 one type among path names (692) · 15 trait hands call on (696) · 16 Arc-held Pin-only method (700) ·
//! 17 impl on Arc before held (704) · 18 Rc downcast (708) · 19 use in calling block (712) ·
//! 20 impl for reference (717).

use crate::support::e2e::Graph;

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

#[test]
fn rit_match_arm_variant_holds_the_method_of_the_type_it_holds() {
    // slow: a cold index of the whole fork-wide FILES fixture, on purpose: its namesake and trait decoys in other modules
    // are what the match arm must tell apart, so the index is not shared or trimmed.
    // fork :626-630: `Commands::Build(opts)` holds an `Overrides<BuildArgs>`, whatever else has a `build`.
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/cli.rs", "dispatch"),
        ["src/cli.rs@17", "src/overrides.rs@8"]
    );
}

#[test]
fn rit_reaches_what_ref_box_rc_and_arc_hold() {
    // fork :632-637.
    let g = Graph::index(FILES);
    assert_eq!(g.calls_at("src/start.rs", "shared"), ["src/server.rs@8"]);
    assert_eq!(g.calls_at("src/start.rs", "boxed"), ["src/work.rs@4"]);
    assert_eq!(g.calls_at("src/start.rs", "counted"), ["src/work.rs@4"]);
    assert_eq!(g.calls_at("src/start.rs", "borrowed"), ["src/server.rs@8"]);
}

#[test]
fn rit_reads_a_type_written_through_a_path_or_the_value_a_let_is_built_from() {
    // fork :639-643.
    let g = Graph::index(FILES);
    assert_eq!(g.calls_at("src/start.rs", "pathed"), ["src/work.rs@4"]);
    assert_eq!(
        g.calls_at("src/start.rs", "built"),
        ["src/server.rs@4", "src/server.rs@8"]
    );
    assert_eq!(
        g.calls_at("src/start.rs", "annotated"),
        ["src/server.rs@4", "src/server.rs@8"]
    );
}

#[test]
fn rit_is_the_method_of_the_type_the_files_use_names_among_types_sharing_its_name() {
    // fork :645-648.
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/use_app.rs", "read"),
        ["src/app/config.rs@4"]
    );
    assert_eq!(
        g.calls_at("src/use_net.rs", "read"),
        ["src/net/config.rs@4"]
    );
}

#[test]
fn rit_is_the_impl_of_the_trait_in_scope_then_the_traits_provided_method() {
    // fork :650-652.
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/canvas.rs", "show"),
        ["src/render.rs@4", "src/widget.rs@11"]
    );
}

#[test]
fn rit_is_the_traits_method_through_impl_trait_dyn_trait_and_box_dyn_trait() {
    // fork :654-656.
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/canvas.rs", "paint_all"),
        ["src/render.rs@4"]
    );
}

#[test]
fn rit_is_the_impls_own_types_method_through_self() {
    // fork :658-660.
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/settings.rs", "merge"),
        ["src/settings.rs@4"]
    );
}

#[test]
fn rit_is_no_project_method_for_a_type_from_outside_the_project() {
    // fork :662-664: `std::fs::File` has no project method, whatever namesake the project declares.
    let g = Graph::index(FILES);
    assert_eq!(g.calls_at("src/disk.rs", "persist"), Vec::<String>::new());
}

#[test]
fn rit_never_takes_the_type_of_a_declaration_an_inner_binding_shadows() {
    // fork :666-668: `if let Some(srv) = spare()` shadows the parameter `srv: Server`.
    let g = Graph::index(FILES);
    let calls = g.calls_at("src/shadow.rs", "shadowed");
    assert!(
        !calls.iter().any(|t| t.starts_with("src/server.rs")),
        "{calls:?}"
    );
}

// fork :670-675 (case 10): shared method routing covers an unread free-function initializer and an outside trait.
// Both assertion groups below check the targets written by the fork.

#[test]
fn rit_u3_a_value_built_by_a_free_function_takes_the_method_its_name_strategy_finds() {
    // fork :670-675, first group: `let e = engine(); e.ignite();`; no declaration writes the type.
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/fallback.rs", "go"),
        ["src/fallback.rs@4", "src/fallback.rs@7"]
    );
}

#[test]
fn rit_u3_a_value_known_only_by_an_outside_trait_takes_the_project_implementation() {
    // fork :670-675, second group: a `Box<dyn netlib::Runtime>` is any implementation's, the project's among them.
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/complete.rs", "check"),
        ["src/complete.rs@4", "src/complete.rs@7"]
    );
}

#[test]
fn rit_is_the_enum_method_for_a_value_a_struct_variant_literal_builds() {
    // fork :677-679: `result = Outcome::Ignore { note: None }` then `result.escalate(..)`.
    let g = Graph::index(FILES);
    assert_eq!(g.calls_at("src/runner.rs", "decide"), ["src/runner.rs@7"]);
}

#[test]
fn rit_is_the_method_an_impl_of_a_type_alias_declares_by_the_aliases_name() {
    // fork :681-686: `TypedStatement` is `Statement<u32>`; a generic enum's variant holds `Statement<T>`.
    let g = Graph::index(FILES);
    assert_eq!(g.calls_at("src/ast.rs", "visit"), ["src/ast.rs@9"]);
    assert_eq!(g.calls_at("src/ast.rs", "typed"), ["src/ast.rs@21"]);
}

#[test]
fn rit_is_the_impls_method_not_the_declaration_of_a_trait_sharing_the_types_name() {
    // fork :688-690.
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/http.rs", "fetch"),
        ["src/http.rs@10", "src/http.rs@4"]
    );
}

#[test]
fn rit_is_the_method_of_the_one_type_among_those_the_path_may_name_that_has_it() {
    // fork :692-694: `Arc::new(Semaphore::new())` with `use crate::sync::Semaphore` (the `pub use` of semaphore.rs).
    let g = Graph::index(FILES);
    assert!(
        g.calls_at("src/use_sync.rs", "take")
            .contains(&"src/sync/semaphore.rs@8".to_string()),
        "{:?}",
        g.calls_at("src/use_sync.rs", "take")
    );
}

#[test]
fn rit_is_no_project_traits_method_that_hands_the_call_on_to_the_outside_types_own() {
    // fork :696-698: `listener: TcpListener` (external) has no project method.
    let g = Graph::index(FILES);
    assert_eq!(g.calls_at("src/serve.rs", "addr"), Vec::<String>::new());
}

#[test]
fn rit_reaches_through_an_arc_a_method_only_pin_has_of_its_own() {
    // fork :700-702: `once.set` on `Arc<SetOnce>` and the `SetOnce::new` the `Arc::new` argument calls.
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/once.rs", "fill"),
        ["src/once.rs@10", "src/once.rs@6"]
    );
}

#[test]
fn rit_is_a_project_impl_on_the_arc_itself_before_what_the_arc_holds() {
    // fork :704-706: `impl Schedule for Arc<Handle>` (line 10) before `Handle::spawn` (line 14).
    let g = Graph::index(FILES);
    assert_eq!(
        g.calls_at("src/sched.rs", "run"),
        ["src/sched.rs@10", "src/sched.rs@14"]
    );
}

#[test]
fn rit_reaches_the_held_types_downcast_through_an_rc() {
    // fork :708-710.
    let g = Graph::index(FILES);
    assert_eq!(g.calls_at("src/form.rs", "get"), ["src/form.rs@5"]);
}

#[test]
fn rit_is_the_type_a_use_in_the_calling_block_names() {
    // fork :712-715: each `use` sits inside its own function body.
    let g = Graph::index(FILES);
    assert_eq!(g.calls_at("src/flags.rs", "context"), ["src/flags.rs@3"]);
    assert_eq!(g.calls_at("src/flags.rs", "field"), ["src/flags.rs@7"]);
}

#[test]
fn rit_is_the_impl_for_a_reference_on_a_reference_and_for_a_value_on_a_value() {
    // fork :717-720.
    let g = Graph::index(FILES);
    assert_eq!(g.calls_at("src/doc_use.rs", "by_ref"), ["src/doc.rs@12"]);
    assert_eq!(g.calls_at("src/doc_use.rs", "by_value"), ["src/doc.rs@6"]);
}

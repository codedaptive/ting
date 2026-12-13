//! The shared Rust routing (the name-strategy fallback, the scoped call chain, the late retry), over the whole
//! extractor and resolver (`Graph`).
//!
//! Ported, Rust half only: fork rust-go-call-shape.test.ts (f2b04c92, the Rust test at lines 83-87: a bare call is never
//! a method, a std-named chained call needs a receiver named after its owner, a project chain name keeps its match),
//! and the four contracts of the pinned resolution.test.ts Rust chained associated-function block (5004-5071):
//! `Foo::new().bar()` and a `Self` return reach `Foo::bar` and never `Aaa::bar`; `Foo::with(Config).build()`
//! reaches `Foo::build`; a trait default reached through conformance is `Drawable::draw`, not `Decoy::draw`; and a
//! type with no such member, nor any supertype with it, gets no edge.
//!
//! The std-type and no-member chain controls reject project namesakes: a scoped chain must validate the factory's
//! return type and find the method on that type or a supertype.
//! A path chain's own path call (`util::Foo::new`) follows the pinned fork resolver at 4fdda779 (rustPathTarget).
//! Not ported: the Go half of rust-go-call-shape (this routing does not enable Go).

use crate::support::e2e::Graph;
use ::shared_model::EdgeKind;
use ::shared_model::NodeKind;

const MANIFEST: &str = "[package]\nname = \"app\"\nversion = \"0.1.0\"\n";

const GUARD: &str = r#"pub struct MutexGuard;
impl MutexGuard {
    pub fn map(self) -> Self { self }
}
pub struct CookieJar;
impl CookieJar {
    pub fn get(&self) -> Option<u8> { None }
}
pub struct Arg;
impl Arg {
    pub fn short(self, c: char) -> Self { self }
}
pub fn flag(name: &str) -> Arg { Arg }
"#;

const MAIN: &str = r#"mod guard;
use guard::flag;
fn get(handler: u8) -> u8 { handler }
fn run(sym: Option<&str>) {
    let _ = sym.map(|s| s.len());
    let _ = get(1);
    let _ = flag("n").short('n');
}
fn main() { run(None); }
"#;

const FACTORY: &str = r#"struct Aaa { _x: i32 }
impl Aaa { fn bar(&self) {} }
struct Foo { _x: i32 }
impl Foo {
    fn new() -> Foo { Foo { _x: 0 } }
    fn make() -> Self { Foo { _x: 0 } }
    fn bar(&self) {}
}
fn caller() {
    Foo::new().bar();
    Foo::make().bar();
}
"#;

const FACTORY_ARGS: &str = r#"struct Config;
struct Foo { _x: i32 }
impl Foo {
    fn with(c: Config) -> Foo { Foo { _x: 0 } }
    fn build(&self) {}
}
fn caller() { Foo::with(Config).build(); }
"#;

const CONFORMANCE: &str = r#"struct Foo { _x: i32 }
impl Foo { fn new() -> Foo { Foo { _x: 0 } } }
struct Decoy { _x: i32 }
impl Decoy { fn draw(&self) {} }
trait Drawable { fn draw(&self) {} }
impl Drawable for Foo {}
fn caller() { Foo::new().draw(); }
"#;

const NO_MEMBER: &str = r#"struct Foo { _x: i32 }
impl Foo { fn new() -> Foo { Foo { _x: 0 } } }
struct Other { _x: i32 }
impl Other { fn only_other(&self) {} }
fn caller() { Foo::new().only_other(); }
"#;

const STD_OWNER: &str = r#"pub struct Pool;
impl Pool { pub fn len(&self) -> usize { 0 } }
pub fn caller() -> usize { Vec::new().len() }
"#;

/// A one-file crate, `src/main.rs` holding `source`.
fn index_main(source: &str) -> Graph {
    Graph::index(&[("Cargo.toml", MANIFEST), ("src/main.rs", source)])
}

fn index_guard() -> Graph {
    Graph::index(&[
        ("Cargo.toml", MANIFEST),
        ("src/guard.rs", GUARD),
        ("src/main.rs", MAIN),
    ])
}

/// The names of the functions whose `calls` edges reach the method `qualified`, sorted once each (the fork's
/// `callerNamesOf`). The method must exist: a missing one would make every "no caller" assertion pass.
fn callers_of(g: &Graph, qualified: &str) -> Vec<String> {
    let target = g
        .nodes()
        .iter()
        .find(|n| n.kind == NodeKind::Method && n.qualified_name == qualified)
        .unwrap_or_else(|| panic!("no method {qualified}"));
    let mut names: Vec<String> = g
        .into_node(&target.id, &[EdgeKind::Calls])
        .into_iter()
        .map(|(_, source)| source.name.clone())
        .collect();
    names.sort();
    names.dedup();
    names
}

/// A crate of `sources` (`src/...` paths), with its manifest.
fn index_crate(sources: &[(&str, &str)]) -> Graph {
    let mut files = vec![("Cargo.toml", MANIFEST)];
    files.extend_from_slice(sources);
    Graph::index(&files)
}

const FOO: &str = r#"struct Foo { _x: i32 }
impl Foo {
    fn new() -> Foo { Foo { _x: 0 } }
    fn bar(&self) {}
}
"#;

pub(crate) mod chains;
pub(crate) mod method_names;
pub(crate) mod bindings;

// codechi:test zit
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
use ::shared::EdgeKind;
use ::shared::NodeKind;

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

#[test]
fn rit_u3_a_bare_call_never_reaches_a_method_of_its_name() {
    // fork rust-go-call-shape.test.ts: `get(1)` is the free `get`, not `CookieJar::get` (axum's routing `get(h)`).
    let g = index_guard();
    let targets = g.call_targets("src/main.rs", "run");
    assert!(targets.contains(&"get".to_string()), "{targets:?}");
    assert!(
        !targets.contains(&"CookieJar::get".to_string()),
        "{targets:?}"
    );
}

#[test]
fn rit_u3_a_std_named_chain_on_a_receiver_not_named_after_its_owner_is_no_project_method() {
    // fork rust-go-call-shape.test.ts: `sym.map(…)` is Option's `map`, not `MutexGuard::map`.
    let g = index_guard();
    assert!(g
        .nodes()
        .iter()
        .any(|n| n.qualified_name == "MutexGuard::map"));
    let targets = g.call_targets("src/main.rs", "run");
    assert!(
        !targets.contains(&"MutexGuard::map".to_string()),
        "{targets:?}"
    );
}

#[test]
fn rit_u3_a_project_chain_name_keeps_its_method() {
    // fork rust-go-call-shape.test.ts: `flag("n").short('n')` reaches `Arg::short` (clap's builder chain).
    let g = index_guard();
    let targets = g.call_targets("src/main.rs", "run");
    assert!(targets.contains(&"Arg::short".to_string()), "{targets:?}");
}

#[test]
fn rit_u3_a_factory_chain_reaches_its_types_method_for_a_concrete_or_self_return() {
    // resolution.test.ts:5004-5018: `Foo::new().bar()` and `Foo::make().bar()` (a `Self` return) reach `Foo::bar`,
    // never the `Aaa::bar` decoy.
    let g = index_main(FACTORY);
    assert_eq!(callers_of(&g, "Foo::bar"), ["caller"]);
    assert_eq!(callers_of(&g, "Aaa::bar"), Vec::<String>::new());
}

#[test]
fn rit_u3_a_factory_chain_with_arguments_reaches_its_method() {
    // resolution.test.ts:5020-5033: `Foo::with(Config).build()` reaches `Foo::build`.
    let g = index_main(FACTORY_ARGS);
    assert_eq!(callers_of(&g, "Foo::build"), ["caller"]);
}

#[test]
fn rit_u3_a_chain_reaches_a_trait_default_through_conformance_and_not_a_decoy() {
    // resolution.test.ts:5035-5050: `Foo::new().draw()` reaches the trait's default `Drawable::draw` that `Foo`
    // conforms to, never the `Decoy::draw` namesake.
    let g = index_main(CONFORMANCE);
    assert_eq!(callers_of(&g, "Drawable::draw"), ["caller"]);
    assert_eq!(callers_of(&g, "Decoy::draw"), Vec::<String>::new());
}

#[test]
fn rit_u3_a_chain_whose_type_and_supertypes_lack_the_method_creates_no_edge() {
    // resolution.test.ts:5052-5071 (guard): `Foo` has no `only_other`, so the call attaches to no `Other::only_other`.
    let g = index_main(NO_MEMBER);
    assert_eq!(callers_of(&g, "Other::only_other"), Vec::<String>::new());
}

#[test]
fn rit_u3_a_chain_on_a_std_type_names_no_project_method() {
    // Control: `Vec::new()` is no project type, so its `.len()` is no `Pool::len`, whatever `Pool` declares.
    let g = index_main(STD_OWNER);
    assert_eq!(callers_of(&g, "Pool::len"), Vec::<String>::new());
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

#[test]
fn rit_u3_a_chain_continued_on_the_next_line_reaches_its_method() {
    // fork name-matcher.ts:5880-5891 (rustGoCallShape): a link on a following `.` line belongs to the chain's head.
    let src = r#"struct Foo { _x: i32 }
impl Foo {
    fn new() -> Foo { Foo { _x: 0 } }
    fn bar(&self) {}
}
fn caller() {
    let _v = Foo::new()
        .bar();
}
"#;
    let g = index_main(src);
    assert_eq!(callers_of(&g, "Foo::bar"), ["caller"]);
}

#[test]
fn rit_u3_a_chain_after_multibyte_text_on_its_line_reaches_its_method() {
    // fork rust-go-call-shape / kernel UTF-16 columns: the emoji and Cyrillic before the chain do not move it.
    let src = r#"struct Foo { _x: i32 }
impl Foo {
    fn new() -> Foo { Foo { _x: 0 } }
    fn bar(&self) {}
}
fn caller() {
    let crab = "🦀Я"; Foo::new().bar();
}
"#;
    let g = index_main(src);
    assert_eq!(callers_of(&g, "Foo::bar"), ["caller"]);
}

#[test]
fn rit_u3_a_std_named_call_on_a_tuple_receiver_names_no_project_method() {
    // fork name-matcher.ts:5970 (isRustGoCallTarget): a tuple's method is no named type's, whatever its name.
    let g = index_main(
        r#"pub struct Pool;
impl Pool { pub fn len(&self) -> usize { 0 } }
pub fn caller(v: Vec<u8>) -> usize { (v, 2).len() }
"#,
    );
    assert_eq!(callers_of(&g, "Pool::len"), Vec::<String>::new());
}

#[test]
fn rit_u3_a_std_named_call_on_a_receiver_sharing_the_owners_word_reaches_the_method() {
    // fork name-matcher.ts:5979: `pool.len()` keeps Pool's `len`, since the receiver shares the owner's word.
    let g = index_main(
        r#"pub struct Pool;
impl Pool { pub fn len(&self) -> usize { 0 } }
pub fn make_pool() -> Pool { Pool }
pub fn caller() -> usize {
    let pool = make_pool();
    pool.len()
}
"#,
    );
    assert_eq!(callers_of(&g, "Pool::len"), ["caller"]);
}

#[test]
fn rit_u3_a_std_named_call_on_an_unrelated_receiver_names_no_project_method() {
    // fork name-matcher.ts:5979: `list.len()` does not share Pool's word, so Pool's `len` is no candidate.
    let g = index_main(
        r#"pub struct Pool;
impl Pool { pub fn len(&self) -> usize { 0 } }
pub fn make_list() -> Vec<u8> { Vec::new() }
pub fn caller() -> usize {
    let list = make_list();
    list.len()
}
"#,
    );
    assert_eq!(callers_of(&g, "Pool::len"), Vec::<String>::new());
}

#[test]
fn rit_u3_a_std_named_call_on_self_keeps_the_types_own_method() {
    // fork name-matcher.ts:5979: a `self` receiver keeps its std-named method whatever the name.
    let g = index_main(
        r#"pub struct Pool;
impl Pool {
    pub fn len(&self) -> usize { 0 }
    pub fn grow(&self) -> usize { self.len() }
}
"#,
    );
    assert_eq!(callers_of(&g, "Pool::len"), ["grow"]);
}

#[test]
fn rit_u3_a_project_type_chain_with_a_std_named_method_reaches_it() {
    // fork name-matcher.ts:29786-29792 (matchScopedCallChain): `Pool::new().len()` names Pool's own `len`, though `len`
    // is a std name; only the owner-named guess needs the receiver check.
    let g = index_main(
        r#"pub struct Pool;
impl Pool {
    pub fn new() -> Pool { Pool }
    pub fn len(&self) -> usize { 0 }
}
pub fn caller() -> usize { Pool::new().len() }
"#,
    );
    assert_eq!(callers_of(&g, "Pool::len"), ["caller"]);
}

#[test]
fn rit_u3_a_path_chain_reaches_its_method_in_another_module() {
    // fork name-matcher.ts:29786-29792: `util::Foo::new().bar()` reaches the `Foo::bar` of the module it names (line 4).
    // fork name-matcher.ts:11172-11258 at 4fdda779 (rustPathTarget): `util::Foo::new` is a 3-segment typed call path,
    // walked to util's `Foo`, then its member `new` (line 3). No fork test pins this list; the trace of that code is
    // the evidence.
    let g = index_crate(&[
        ("src/util.rs", FOO),
        (
            "src/main.rs",
            "mod util;\nfn caller() {\n    util::Foo::new().bar();\n}\n",
        ),
    ]);
    assert_eq!(
        g.calls_at("src/main.rs", "caller"),
        ["src/util.rs@3", "src/util.rs@4"]
    );
}

#[test]
fn rit_u3_a_bare_call_reaches_a_free_function_imported_into_scope() {
    // fork rust-use-call.test.ts: a `use` brings the free function into scope, so the bare call reaches it.
    let g = index_crate(&[
        ("src/util.rs", "pub fn helper() {}\n"),
        (
            "src/main.rs",
            "mod util;\nuse util::helper;\nfn caller() {\n    helper();\n}\n",
        ),
    ]);
    assert!(
        g.call_targets("src/main.rs", "caller")
            .contains(&"helper".to_string()),
        "{:?}",
        g.call_targets("src/main.rs", "caller")
    );
}

#[test]
fn rit_u3_a_bare_call_names_no_free_function_it_does_not_bring_into_scope() {
    // fork name-matcher.ts:29181 (isRustNameInScope): `helper()` without a `use` names no function of another module.
    let g = index_crate(&[
        ("src/util.rs", "pub fn helper() {}\n"),
        (
            "src/main.rs",
            "mod util;\nfn caller() {\n    helper();\n}\n",
        ),
    ]);
    assert!(
        !g.call_targets("src/main.rs", "caller")
            .contains(&"helper".to_string()),
        "{:?}",
        g.call_targets("src/main.rs", "caller")
    );
}

#[test]
fn rit_u3_a_bare_call_names_no_method_of_its_name_in_another_module() {
    // fork name-matcher.ts:5964-5967,29206 (isRustGoCallTarget): a bare `take()` cannot name `Buf::take`.
    let g = index_crate(&[
        (
            "src/buf.rs",
            "pub struct Buf;\nimpl Buf {\n    pub fn take(&self) {}\n}\n",
        ),
        ("src/main.rs", "mod buf;\nfn caller() {\n    take();\n}\n"),
    ]);
    assert!(
        !g.call_targets("src/main.rs", "caller")
            .contains(&"Buf::take".to_string()),
        "{:?}",
        g.call_targets("src/main.rs", "caller")
    );
}

#[test]
fn rit_u3_an_unread_shadow_of_a_project_type_guesses_by_the_method_name() {
    // fork name-matcher.ts:21794-21829: `let heap = spare();` shadows the `TopKHeap` of line 10 (written `let heap=`,
    // the spelling fork name-matcher.ts:20264 reads) without a type, so
    // that type is discarded and the call is left to the name strategies, which find the one `frobnicate`.
    let g = index_main(
        r#"pub struct TopKHeap;
impl TopKHeap {
    pub fn new() -> Self { TopKHeap }
}
pub struct Widget;
impl Widget {
    pub fn frobnicate(&self) {}
}
pub fn caller() {
    let heap= TopKHeap::new();
    let heap = spare();
    heap.frobnicate();
}
"#,
    );
    assert_eq!(callers_of(&g, "Widget::frobnicate"), ["caller"]);
}

#[test]
fn rit_u3_an_unread_shadow_of_an_external_type_names_no_project_method() {
    // fork name-matcher.ts:21827-21828: the earlier `Vec` (written `let heap=`, the spelling of name-matcher.ts:20264)
    // is an outside type, so the unread shadow rejects the call.
    let g = index_main(
        r#"pub struct Widget;
impl Widget {
    pub fn frobnicate(&self) {}
}
pub fn caller() {
    let heap= Vec::new();
    let heap = spare();
    heap.frobnicate();
}
"#,
    );
    assert_eq!(callers_of(&g, "Widget::frobnicate"), Vec::<String>::new());
}

// codechi:test zit
//! Fork rust-assoc-qualified-self.test.ts (f2b04c92): a trait's associated type is named through a qualified self,
//! `<T as Trait>::X`, and as a binding in a trait's arguments, `Iterator<Item = T>`. Neither names a module item; the
//! first names an impl's own only when its self is `Self` in that impl or the impl's type. Fixture as in the fork's
//! `beforeAll`. The fork's `targetsOn(file, line, name)` is `Graph::targets_on`, over every edge kind.

use crate::support::e2e::Graph;

const FILES: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        "[package]\nname = \"web\"\nversion = \"0.1.0\"\n",
    ),
    (
        "src/lib.rs",
        "pub mod handler;\npub mod serve;\npub mod strip;\n",
    ),
    // A trait's own `<Self as …>::Future` is the trait's, not an impl's below it.
    (
        "src/handler.rs",
        r#"pub trait Handler {
    type Future;

    fn call(self) -> <Self as Handler>::Future;
}

pub struct IntoHandler;

impl Handler for IntoHandler {
    type Future = u8;

    fn call(self) -> <Self as Handler>::Future {
        0
    }
}
"#,
    ),
    // `<L as Listener>::Io` with `L` a generic names no impl's.
    (
        "src/serve.rs",
        r#"pub trait Listener {
    type Io;
}

pub struct Ready;

impl Listener for Ready {
    type Io = u16;
}

pub fn handle<L: Listener>(io: <L as Listener>::Io) {}

pub fn ready(io: <Ready as Listener>::Io) {}
"#,
    ),
    // A binding names the trait's associated type, not a same-file `enum Item`.
    (
        "src/strip.rs",
        r#"pub enum Item<T> {
    Both(T, T),
}

pub fn segments(s: &str) -> impl Iterator<Item = &str> {
    s.split('/')
}

pub fn zip(a: Vec<u8>) -> impl Iterator<Item = Item<u8>> {
    a.into_iter().map(|x| Item::Both(x, x))
}
"#,
    ),
];

#[test]
fn rit_reads_self_as_trait_x_as_self_x_the_impls_own_in_its_impl_and_nothing_in_the_trait() {
    // fork :104-107: `<Self as Handler>::Future` on the trait's own `call` (line 4) names nothing; on the impl's
    // `call` (line 12) it names the impl's `type Future = u8` (line 10).
    let g = Graph::index(FILES);
    assert_eq!(
        g.targets_on("src/handler.rs", 4, "Future"),
        Vec::<String>::new()
    );
    assert_eq!(
        g.targets_on("src/handler.rs", 12, "Future"),
        ["type_alias IntoHandler::Future src/handler.rs@10"]
    );
}

#[test]
fn rit_links_nothing_through_a_generic_and_the_types_own_impl_through_a_concrete_type() {
    // fork :109-112: `<L as Listener>::Io` with `L: Listener` (serve.rs:11) names nothing; `<Ready as Listener>::Io`
    // (13) names the impl's `type Io = u16` (serve.rs:8).
    let g = Graph::index(FILES);
    assert_eq!(g.targets_on("src/serve.rs", 11, "Io"), Vec::<String>::new());
    assert_eq!(
        g.targets_on("src/serve.rs", 13, "Io"),
        ["type_alias Ready::Io src/serve.rs@8"]
    );
}

#[test]
fn rit_links_nothing_from_a_binding_while_the_type_it_binds_to_still_links() {
    // fork :114-117: `Iterator<Item = &str>` (strip.rs:5) names nothing; `Iterator<Item = Item<u8>>` (9) names the
    // same-file `enum Item` (strip.rs:1).
    let g = Graph::index(FILES);
    assert_eq!(
        g.targets_on("src/strip.rs", 5, "Item"),
        Vec::<String>::new()
    );
    assert_eq!(
        g.targets_on("src/strip.rs", 9, "Item"),
        ["enum Item src/strip.rs@1"]
    );
}

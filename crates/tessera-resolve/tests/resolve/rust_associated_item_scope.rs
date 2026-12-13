//! Fork rust-associated-item-scope.test.ts: bare and module-path names are never an impl/trait's associated items;
//! `Iterator<Item = ...>` is a binding, not a project Item. Self:: type reads inside the impl still link its alias.

use crate::support::e2e::Graph;
use ::shared_model::EdgeKind;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_associated_items_do_not_capture_bare_calls_types_imports_or_external_paths", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[package]\nname = \"web\"\n"),
            ("src/lib.rs", "pub mod de; pub mod value; pub mod response; pub mod routing; pub mod hint; pub mod parts; pub mod error;\n"),
            ("src/de/mod.rs", "macro_rules! declare_error { () => { pub trait Error {} }; }\ndeclare_error!();\npub trait SeqAccess { type Error; }\npub struct Access;\nimpl SeqAccess for Access { type Error = String; }\n"),
            ("src/value.rs", "use crate::de::Error;\npub struct ValueError;\nimpl crate::de::Error for ValueError {}\n"),
            ("src/error.rs", "pub struct Error;\n"),
            ("src/response.rs", "pub struct Body;\npub type Response<T = Body> = http::Response<T>;\n"),
            ("src/routing/mod.rs", "mod tests; mod route;\nuse crate::response::Response;\npub struct Router;\nimpl<B> tower::Service<http::Request<B>> for Router {\ntype Response = Response;\ntype Error = String;\nfn call(&mut self, req: http::Request<B>) -> Result<Self::Response, Self::Error> { todo!() }\n}\n"),
            ("src/routing/tests.rs", "use crate::response::Response;\nfn handler() -> Response { todo!() }\n"),
            ("src/routing/route.rs", "use crate::response::Response;\npub struct Route;\nimpl tower::Service<()> for Route { type Response = Response; }\npub struct RouteFuture;\nimpl RouteFuture { pub fn new(response: Response) -> Self { RouteFuture } }\n"),
            ("src/hint.rs", "use std::str::FromStr;\npub enum Hint { Unknown }\nimpl FromStr for Hint { type Err = String; fn from_str(s: &str) -> Result<Self, Self::Err> { Err(String::new()) } }\npub fn parse() -> Result<(), String> { Err(String::new()) }\n"),
            ("src/parts.rs", "pub trait IntoParts { type Error; }\npub struct Extensions;\nimpl IntoParts for Extensions { type Error = String; }\npub struct HeaderError;\nimpl std::error::Error for HeaderError { fn source(&self) -> Option<&(dyn std::error::Error + 'static)> { None } }\npub struct Jar;\npub struct JarIter;\nimpl Jar { pub fn iter(&self) -> impl Iterator<Item = String> { JarIter } }\nimpl Iterator for JarIter { type Item = String; fn next(&mut self) -> Option<Self::Item> { None } }\n"),
        ]);
        assert!(g
            .targets_of("src/hint.rs", "Err", &[EdgeKind::Calls])
            .is_empty());
        assert_eq!(
            g.targets_of("src/routing/tests.rs", "Response", &[EdgeKind::References]),
            ["src/response.rs@2"]
        );
        let new_id = &g.node_in("src/routing/route.rs", "new").id;
        let targets: Vec<_> = g
            .out_of(|n| &n.id == new_id, &[EdgeKind::References])
            .into_iter()
            .filter(|(_, t)| t.name == "Response")
            .map(|(_, t)| t.file_path.as_str())
            .collect();
        assert_eq!(targets, ["src/response.rs"]);
        let source = &g.node_in("src/parts.rs", "source").id;
        assert!(g
            .out_of(|n| &n.id == source, &[])
            .iter()
            .all(|(_, n)| n.name != "Error"));
        assert!(g
            .out_of(|n| n.file_path == "src/value.rs", &[])
            .iter()
            .all(|(_, n)| n.name != "Error"));
        let iter = &g.node_in("src/parts.rs", "iter").id;
        assert!(g
            .out_of(|n| &n.id == iter, &[])
            .iter()
            .all(|(_, n)| n.name != "Item"));
        assert_eq!(
            g.targets_of("src/hint.rs", "Err", &[EdgeKind::References]),
            ["src/hint.rs@3"]
        );
        assert_eq!(
            g.targets_of("src/parts.rs", "Item", &[EdgeKind::References]),
            ["src/parts.rs@9"]
        );
        let call = &g.node_in("src/routing/mod.rs", "call").id;
        let mut associated: Vec<_> = g
            .out_of(|n| &n.id == call, &[EdgeKind::References])
            .into_iter()
            .map(|(_, n)| format!("{}@{}", n.name, n.start_line))
            .collect();
        associated.sort();
        assert_eq!(associated, ["Error@6", "Response@5"]);
    }),
];

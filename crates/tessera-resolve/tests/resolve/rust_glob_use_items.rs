//! Fork rust-glob-use-items.test.ts: transitive public globs, crate aliases, private imports, parent globs and
//! same-named modules in different crates. The fixture keeps the fork's public/private reexport boundaries.

use crate::support::e2e::Graph;
use ::shared_model::EdgeKind;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_globs_bring_only_what_the_walked_module_passes_on", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[workspace]\nmembers = [\"app\", \"core\", \"dioxus\", \"hooks\", \"rsx\"]\n"),
            ("dioxus/Cargo.toml", "[package]\nname = \"dioxus\"\n[dependencies]\ndioxus-core = { path = \"../core\" }\ndioxus-hooks = { path = \"../hooks\" }\n"),
            ("dioxus/src/lib.rs", "pub use dioxus_core::Ok;\npub use dioxus_hooks as hooks;\npub mod types;\npub mod prelude { pub use crate::hooks::*; pub use crate::macros::*; pub use dioxus_core::{Element, ScopeId}; }\n"),
            ("dioxus/src/types.rs", "pub struct Config;\n"),
            ("core/Cargo.toml", "[package]\nname = \"dioxus-core\"\n"),
            ("core/src/lib.rs", "pub type Element = Option<u8>;\npub struct ScopeId(pub usize);\npub fn Ok(value: u8) -> Result<u8, ()> { Result::Ok(value) }\n"),
            ("hooks/Cargo.toml", "[package]\nname = \"dioxus-hooks\"\n[dependencies]\ndioxus-core = { path = \"../core\" }\n"),
            ("hooks/src/lib.rs", "mod use_effect; mod use_signal;\npub use use_effect::*;\npub use use_signal::*;\n"),
            ("hooks/src/use_effect.rs", "use dioxus_core::*;\npub fn use_effect() {}\n"),
            ("hooks/src/use_signal.rs", "pub fn use_signal(init: u8) -> u8 { init }\n"),
            ("rsx/Cargo.toml", "[package]\nname = \"dioxus-rsx\"\n"),
            ("rsx/src/lib.rs", "pub struct Element;\npub struct ScopeId;\npub fn use_signal() {}\n"),
            ("app/Cargo.toml", "[package]\nname = \"app\"\n[dependencies]\ndioxus = { path = \"../dioxus\" }\n"),
            ("app/src/main.rs", "mod a; mod error; mod run; mod types;\nuse dioxus::prelude::*;\nfn app(scope: ScopeId) -> Element { use_signal(0); use_effect(); None }\nfn parse() -> Result<u8, ()> { Ok(1) }\nfn main() {}\n"),
            ("app/src/a/mod.rs", "mod b; mod c;\npub fn helper() {}\n"),
            ("app/src/a/b.rs", "use super::*;\npub fn run() { helper(); }\n"),
            ("app/src/a/c.rs", "pub fn helper() {}\n"),
            ("app/src/error.rs", "pub type Result<T> = std::result::Result<T, ()>;\n"),
            ("app/src/types.rs", "pub struct Config;\n"),
            ("app/src/run.rs", "use crate::error::*;\nuse dioxus::types::*;\npub fn go(config: Config) -> Result<()> { Ok(()) }\n"),
        ]);
        let main = "app/src/main.rs";
        assert_eq!(
            g.targets_of(main, "Element", &[EdgeKind::References]),
            ["core/src/lib.rs@1"]
        );
        assert_eq!(
            g.targets_of(main, "ScopeId", &[EdgeKind::References]),
            ["core/src/lib.rs@2"]
        );
        assert_eq!(
            g.targets_of(main, "use_signal", &[EdgeKind::Calls]),
            ["hooks/src/use_signal.rs@1"]
        );
        assert_eq!(
            g.targets_of(main, "use_effect", &[EdgeKind::Calls]),
            ["hooks/src/use_effect.rs@2"]
        );
        assert!(g.targets_of(main, "Ok", &[EdgeKind::Calls]).is_empty());
        assert_eq!(
            g.targets_of("app/src/a/b.rs", "helper", &[EdgeKind::Calls]),
            ["app/src/a/mod.rs@2"]
        );
        assert_eq!(
            g.targets_of("app/src/run.rs", "Config", &[EdgeKind::References]),
            ["dioxus/src/types.rs@1"]
        );
        assert_eq!(
            g.targets_of("app/src/run.rs", "Result", &[EdgeKind::References]),
            ["app/src/error.rs@1"]
        );
    }),
];

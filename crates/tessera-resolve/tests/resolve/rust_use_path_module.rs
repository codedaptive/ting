//! Fork rust-use-path-module.test.ts: the use path's module chooses its item, including macro reexports and inline
//! modules. The edited-use/sync case belongs to sync; its cold `super::Mutex` binding is asserted here.

use crate::support::e2e::Graph;
use ::shared_model::EdgeKind;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_use_walks_its_module_reexports_and_inline_modules_instead_of_ranking_namesakes", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[workspace]\nmembers = [\"tokio\", \"tokio-stream\"]\n"),
            ("tokio/Cargo.toml", "[package]\nname = \"tokio\"\n"),
            ("tokio/src/lib.rs", "pub mod sync;\npub mod signal;\npub mod net;\n"),
            ("tokio/src/net.rs", "pub struct Receiver;\npub struct Sender;\npub struct Ready;\npub struct Mutex;\n"),
            ("tokio/src/sync/mod.rs", "macro_rules! cfg_sync { ($($i:item)*) => { $($i)* } }\ncfg_sync! { mod mutex; pub use mutex::Mutex; pub mod watch; }\npub mod futures { pub use super::notify::Notified; pub struct Ready; }\nmod notify;\npub mod broadcast;\n"),
            ("tokio/src/sync/mutex.rs", "pub struct Mutex;\n"),
            ("tokio/src/sync/notify.rs", "pub struct Notified;\n"),
            ("tokio/src/sync/watch.rs", "macro_rules! sender { () => { pub struct Sender; } }\nsender!();\npub struct Receiver;\npub fn channel() -> Receiver { Receiver }\n"),
            ("tokio/src/sync/broadcast.rs", "use super::Mutex;\npub fn tail(lock: Mutex) {}\n"),
            ("tokio/src/signal/mod.rs", "use crate::sync::futures::{Notified, Ready};\nuse crate::sync::watch::{channel, Receiver, Sender};\nuse crate::sync::Mutex;\nuse crate::gen::Thing;\npub fn make(lock: Mutex) -> Receiver { channel() }\npub fn send(tx: Sender) {}\npub fn wait(n: Notified, r: Ready, t: Thing) {}\n"),
            ("tokio/src/signal/thing.rs", "pub struct Thing;\n"),
            ("tokio/tests/sync_watch.rs", "use tokio::sync::watch::Receiver;\nfn rx(r: Receiver) -> Receiver { r }\n"),
            ("tokio-stream/Cargo.toml", "[package]\nname = \"tokio-stream\"\n[dependencies]\ntokio = { path = \"../tokio\" }\n"),
            ("tokio-stream/src/lib.rs", "pub mod wrappers;\n"),
            ("tokio-stream/src/wrappers.rs", "use tokio::sync::watch::Receiver;\npub fn stream(rx: Receiver) -> Receiver { rx }\n"),
        ]);
        let refs = &[EdgeKind::References];
        for file in [
            "tokio/src/signal/mod.rs",
            "tokio/tests/sync_watch.rs",
            "tokio-stream/src/wrappers.rs",
        ] {
            assert_eq!(
                g.targets_of(file, "Receiver", refs),
                ["tokio/src/sync/watch.rs@3"]
            );
        }
        for file in ["tokio/src/signal/mod.rs", "tokio/src/sync/broadcast.rs"] {
            assert_eq!(
                g.targets_of(file, "Mutex", refs),
                ["tokio/src/sync/mutex.rs@1"]
            );
        }
        let signal = "tokio/src/signal/mod.rs";
        assert_eq!(
            g.targets_of(signal, "Ready", refs),
            ["tokio/src/sync/mod.rs@3"]
        );
        assert_eq!(
            g.targets_of(signal, "Notified", refs),
            ["tokio/src/sync/notify.rs@1"]
        );
        assert_eq!(
            g.targets_of(signal, "channel", &[EdgeKind::Calls]),
            ["tokio/src/sync/watch.rs@4"]
        );
        assert!(g.targets_of(signal, "Sender", refs).is_empty());
        assert_eq!(
            g.targets_of(signal, "Thing", refs),
            ["tokio/src/signal/thing.rs@1"]
        );
    }),
    ("rit_macro_and_trait_namespaces_and_alternative_cfg_reexports_leave_the_project_type_reachable", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[workspace]\nmembers = [\"app\", \"clap\", \"clap_builder\", \"clap_derive\"]\n"),
            ("clap/Cargo.toml", "[package]\nname = \"clap\"\n[dependencies]\nclap_builder = { path = \"../clap_builder\" }\nclap_derive = { path = \"../clap_derive\" }\n"),
            ("clap/src/lib.rs", "pub use clap_builder::*;\npub use clap_derive::ValueEnum;\n"),
            ("clap_builder/Cargo.toml", "[package]\nname = \"clap_builder\"\n"),
            ("clap_builder/src/lib.rs", "mod derive;\npub use crate::derive::ValueEnum;\n"),
            ("clap_builder/src/derive.rs", "pub trait ValueEnum {}\n"),
            ("clap_derive/Cargo.toml", "[package]\nname = \"clap_derive\"\n[lib]\nproc-macro = true\n"),
            ("clap_derive/src/lib.rs", "#[proc_macro_derive(ValueEnum)]\npub fn value_enum(input: TokenStream) -> TokenStream { input }\n"),
            ("app/Cargo.toml", "[package]\nname = \"app\"\n[dependencies]\nclap = { path = \"../clap\" }\nglobal-hotkey = \"0.6\"\n"),
            ("app/src/lib.rs", "mod shell; mod shortcut; mod mobile_shortcut; mod desktop; mod sys; mod user;\n"),
            ("app/src/shell.rs", "use clap::ValueEnum;\npub enum Shell { Bash }\nimpl ValueEnum for Shell {}\n"),
            ("app/src/shortcut.rs", "#[cfg(not(target_os = \"ios\"))]\npub use global_hotkey::HotKey;\n#[cfg(target_os = \"ios\")]\npub use crate::mobile_shortcut::*;\n"),
            ("app/src/mobile_shortcut.rs", "pub struct HotKey;\n"),
            ("app/src/desktop.rs", "use crate::shortcut::HotKey;\npub fn register(key: HotKey) {}\n"),
            ("app/src/sys/mod.rs", "#[cfg(target_os = \"ios\")]\n#[path = \"ios.rs\"]\nmod imp;\n#[cfg(not(target_os = \"ios\"))]\nmod imp;\npub use imp::Handle;\n"),
            ("app/src/sys/imp.rs", "pub use std::fs::File as Handle;\n"),
            ("app/src/sys/ios.rs", "pub struct Handle;\n"),
            ("app/src/user.rs", "use crate::sys::Handle;\npub fn open(handle: Handle) {}\n"),
        ]);
        assert_eq!(
            g.targets_of("app/src/shell.rs", "ValueEnum", &[EdgeKind::Implements]),
            ["clap_builder/src/derive.rs@1"]
        );
        assert_eq!(
            g.targets_of("app/src/desktop.rs", "HotKey", &[EdgeKind::References]),
            ["app/src/mobile_shortcut.rs@1"]
        );
        assert_eq!(
            g.targets_of("app/src/user.rs", "Handle", &[EdgeKind::References]),
            ["app/src/sys/ios.rs@1"]
        );
    }),
];

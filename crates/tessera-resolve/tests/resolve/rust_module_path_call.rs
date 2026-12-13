//! Fork rust-module-path-call.test.ts: module-path calls and imports walk modules, not methods/local functions;
//! inline modules, public reexports, macro reexports, and standard-library module shadows keep their own identities.

use crate::support::e2e::Graph;
use ::shared_model::EdgeKind;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_module_paths_choose_free_items_and_walk_reexports_without_guessing_missing_modules", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[package]\nname = \"app\"\n"),
            ("src/lib.rs", "mod util; mod only; mod a; mod caller; mod importer; mod handle; mod worker; mod twice; mod inline_reexport; mod fs; mod types; mod type_; mod plat; mod walks; mod x; mod b;\npub struct Config;\npub fn root_fn() {}\npub fn via_self() { self::util::take(); }\n"),
            ("src/util.rs", "pub struct Buf;\nimpl Buf { pub fn take(&self) {} }\npub trait Take { fn take(&self); }\nfn outer() { fn take() {} take(); }\npub fn take() {}\n"),
            ("src/only.rs", "pub struct Only;\nimpl Only { pub fn grab(&self) {} }\n"),
            ("src/a/mod.rs", "pub mod b;\n"),
            ("src/a/b.rs", "pub struct Deep;\nimpl Deep { pub fn get(&self) {} }\npub fn get() {}\n"),
            ("src/caller.rs", "use crate::util;\npub fn via_crate() { crate::util::take(); }\npub fn via_super() { super::util::take(); }\npub fn via_module() { util::take(); }\npub fn via_nested() { crate::a::b::get(); }\npub fn via_method_only() { crate::only::grab(); }\npub fn via_missing() { crate::nowhere::take(); }\n"),
            ("src/importer.rs", "use crate::util::take;\nuse crate::{Config};\n"),
            ("src/handle.rs", "pub struct Handle;\n"),
            ("src/worker.rs", "pub use crate::handle::Handle;\nmod dump;\npub trait Lock { type Handle; }\npub struct Guard;\nimpl Lock for Guard { type Handle = u8; }\n"),
            ("src/worker/dump.rs", "use super::Handle;\n"),
            ("src/twice.rs", "mod tests { pub fn pick() {} }\npub fn pick() {}\npub fn via_twice() { crate::twice::pick(); }\n"),
            ("src/inline_reexport.rs", "mod imp { pub fn lone() {} }\npub use imp::*;\npub fn via_inline() { crate::inline_reexport::lone(); }\n"),
            ("src/types/mod.rs", "mod list;\npub use self::list::make_list;\n"),
            ("src/types/list.rs", "pub fn make_list() {}\n"),
            ("src/decoy_list.rs", "pub fn make_list() {}\n"),
            ("src/type_/mod.rs", "pub mod prelude;\npub use prelude::*;\npub struct Type;\nimpl Type { pub fn list() {} }\n"),
            ("src/type_/prelude.rs", "pub fn list() {}\n"),
            ("src/plat/mod.rs", "cfg_if::cfg_if! { if #[cfg(unix)] { mod unix; pub use self::unix::open; } }\n"),
            ("src/plat/unix.rs", "pub fn open() {}\n"),
            ("src/decoy_open.rs", "pub fn open() {}\n"),
            ("src/fs/mod.rs", "pub fn read() {}\n"),
            ("src/walks.rs", "use std::fs;\npub fn via_std() { fs::read(\"x\"); }\npub fn via_block_std() { use std::fs; fs::read(\"x\"); }\npub fn via_reexport() { crate::types::make_list(); }\npub fn via_glob() { crate::type_::list(); }\npub fn via_macro_reexport() { crate::plat::open(); }\n"),
            ("src/b/mod.rs", "pub mod c;\npub fn helper() {}\n"),
            ("src/b/c.rs", "pub fn helper() {}\npub fn via_bare_super() { super::helper(); }\npub fn via_bare_crate() { crate::root_fn(); }\n"),
            ("src/x/mod.rs", "pub mod tested; pub mod shared;\n"),
            ("src/x/shared.rs", "pub fn helper() {}\n"),
            ("src/x/tested.rs", "mod shared;\npub fn tested_helper() {}\nmod tests { use super::tested_helper; fn via_inline_super() { super::shared::helper(); tested_helper(); } }\n"),
            ("src/x/tested/shared.rs", "pub fn helper() {}\n"),
        ]);
        for name in ["via_crate", "via_super", "via_module"] {
            assert_eq!(
                g.calls_of("src/caller.rs", name),
                ["function take src/util.rs:5"]
            );
        }
        assert_eq!(
            g.calls_of("src/lib.rs", "via_self"),
            ["function take src/util.rs:5"]
        );
        assert_eq!(
            g.targets_of("src/importer.rs", "take", &[EdgeKind::Imports]),
            ["src/util.rs@5"]
        );
        assert_eq!(
            g.targets_of("src/importer.rs", "Config", &[EdgeKind::Imports]),
            ["src/lib.rs@2"]
        );
        assert!(g
            .targets_of("src/worker/dump.rs", "Handle", &[EdgeKind::Imports])
            .iter()
            .all(|t| !t.starts_with("src/worker.rs@")));
        assert_eq!(
            g.calls_of("src/caller.rs", "via_nested"),
            ["function get src/a/b.rs:3"]
        );
        for name in ["via_method_only", "via_missing"] {
            assert!(g.calls_of("src/caller.rs", name).is_empty());
        }
        assert_eq!(
            g.calls_of("src/twice.rs", "via_twice"),
            ["function pick src/twice.rs:2"]
        );
        assert_eq!(
            g.calls_of("src/inline_reexport.rs", "via_inline"),
            ["function lone src/inline_reexport.rs:1"]
        );
        for name in ["via_std", "via_block_std"] {
            assert!(g.calls_of("src/walks.rs", name).is_empty());
        }
        assert_eq!(
            g.calls_of("src/b/c.rs", "via_bare_super"),
            ["function helper src/b/mod.rs:2"]
        );
        assert_eq!(
            g.calls_of("src/b/c.rs", "via_bare_crate"),
            ["function root_fn src/lib.rs:3"]
        );
        assert_eq!(
            g.calls_of("src/x/tested.rs", "via_inline_super"),
            [
                "function helper src/x/tested/shared.rs:1",
                "function tested_helper src/x/tested.rs:2"
            ]
        );
        assert_eq!(
            g.targets_of("src/x/tested.rs", "tested_helper", &[EdgeKind::Imports]),
            ["src/x/tested.rs@2"]
        );
        assert_eq!(
            g.calls_of("src/walks.rs", "via_reexport"),
            ["function make_list src/types/list.rs:1"]
        );
        assert_eq!(
            g.calls_of("src/walks.rs", "via_glob"),
            ["function list src/type_/prelude.rs:1"]
        );
        assert_eq!(
            g.calls_of("src/walks.rs", "via_macro_reexport"),
            ["function open src/plat/unix.rs:1"]
        );
    }),
];

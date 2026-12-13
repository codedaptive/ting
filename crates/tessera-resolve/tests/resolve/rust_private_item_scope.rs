//! Fork rust-private-item-scope.test.ts: private aliases/functions, descendant modules, workspace dependencies,
//! workspace-inherited dev dependencies, and a facade's renamed nonmember path dependency.

use crate::support::e2e::Graph;
use ::shared_model::EdgeKind;
use ::shared_model::NodeKind;
use ::shared_model::Visibility;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_private_items_stay_in_their_module_subtree_and_do_not_steal_a_reexported_alias", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[package]\nname = \"cli\"\n"),
            ("src/main.rs", "mod error; mod codegen; mod serve; mod watch;\npub(crate) use error::*;\npub(crate) use codegen::*;\nfn main() {}\n"),
            ("src/error.rs", "pub(crate) type Result<T> = std::result::Result<T, Error>;\npub struct Error;\n"),
            ("src/codegen/mod.rs", "mod patch;\npub(crate) use patch::*;\n"),
            ("src/codegen/patch.rs", "mod jump;\ntype Result<T> = std::result::Result<T, PatchError>;\npub struct PatchError;\nfn checksum() {}\npub fn apply() -> Result<()> { checksum(); todo!() }\n"),
            ("src/codegen/patch/jump.rs", "use super::*;\npub fn jump() -> Result<()> { checksum(); todo!() }\n"),
            ("src/serve.rs", "use crate::Result;\npub fn serve() -> Result<()> { todo!() }\n"),
            ("src/watch.rs", "use crate::{Error, Result};\npub fn watch() -> Result<()> { todo!() }\nfn checksum() {}\npub fn scan() { checksum(); }\n"),
        ]);
        let alias = |file: &str| {
            g.nodes()
                .iter()
                .find(|n| n.file_path == file && n.kind == NodeKind::TypeAlias)
                .unwrap()
        };
        assert_eq!(alias("src/error.rs").visibility, Some(Visibility::Public));
        assert_eq!(
            alias("src/codegen/patch.rs").visibility,
            Some(Visibility::Private)
        );
        for file in ["src/serve.rs", "src/watch.rs"] {
            assert_eq!(
                g.targets_of(file, "Result", &[EdgeKind::References]),
                ["src/error.rs@1"]
            );
        }
        for file in ["src/codegen/patch.rs", "src/codegen/patch/jump.rs"] {
            assert_eq!(
                g.targets_of(file, "Result", &[EdgeKind::References]),
                ["src/codegen/patch.rs@2"]
            );
            assert_eq!(
                g.targets_of(file, "checksum", &[EdgeKind::Calls]),
                ["src/codegen/patch.rs@4"]
            );
        }
        assert_eq!(
            g.targets_of("src/watch.rs", "checksum", &[EdgeKind::Calls]),
            ["src/watch.rs@3"]
        );
    }),
    ("rit_a_workspace_use_reaches_only_its_dependency_or_that_dependencys_reexports", || {
        let g = Graph::index(&[
            ("Cargo.toml", "[workspace]\nmembers = [\"app\", \"examples\", \"facade\", \"helper\"]\n[workspace.dependencies]\nhelper = { path = \"helper\" }\n"),
            ("app/Cargo.toml", "[package]\nname = \"app\"\n[dependencies]\nfacade = { path = \"../facade\" }\n[dev-dependencies]\nhelper.workspace = true\n"),
            ("app/src/lib.rs", "mod io;\n"),
            ("app/src/io/mod.rs", "mod blocking;\n"),
            ("app/src/io/blocking.rs", "fn spawn() {}\npub(crate) fn run() { spawn(); }\n"),
            ("app/tests/notify.rs", "use facade::Thing;\nuse helper::task::spawn;\nfn notified() { spawn(); }\nfn keep(thing: Thing) -> Thing { thing }\n"),
            ("examples/Cargo.toml", "[package]\nname = \"examples\"\n[dependencies]\napp = { path = \"../app\" }\n"),
            ("examples/custom.rs", "mod runtime { pub fn spawn() {} }\nfn main() { runtime::spawn(); }\n"),
            ("facade/Cargo.toml", "[package]\nname = \"facade\"\n[dependencies]\nshared = { package = \"shared-types\", path = \"../types\" }\n"),
            ("facade/src/lib.rs", "pub use shared::Thing;\n"),
            ("helper/Cargo.toml", "[package]\nname = \"helper\"\n"),
            ("helper/src/lib.rs", "pub mod task;\n"),
            ("helper/src/task.rs", "pub fn spawn() {}\n"),
            ("types/Cargo.toml", "[package]\nname = \"shared-types\"\n"),
            ("types/src/lib.rs", "pub struct Thing;\n"),
        ]);
        assert_eq!(
            g.targets_of("app/tests/notify.rs", "spawn", &[EdgeKind::Calls]),
            ["helper/src/task.rs@1"]
        );
        assert_eq!(
            g.targets_of("app/tests/notify.rs", "Thing", &[EdgeKind::References]),
            ["types/src/lib.rs@1"]
        );
        assert_eq!(
            g.targets_of("app/src/io/blocking.rs", "spawn", &[EdgeKind::Calls]),
            ["app/src/io/blocking.rs@1"]
        );
    }),
];

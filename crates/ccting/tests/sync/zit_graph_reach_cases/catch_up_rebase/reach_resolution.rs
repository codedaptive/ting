use ::store::layer_file::OverrideCause;
use ::store::Store;

use super::answers::{assert_calls, node};
use super::reach_binding::{assert_reference_override, waiting, NOTHING};
use super::run_case::run_case;
use crate::support::write;

fn assert_dependency_override(root: &Store, layer: &Store) {
    let caller = node(root, "app/src/lib.rs", "caller", 1);
    assert_calls(root, &caller, &[]);
    assert_eq!(waiting(root, &caller), [("libone::foo".to_string(), 1)]);
    let target = node(layer, "libone/src/lib.rs", "foo", 1);
    assert_calls(layer, &node(layer, "app/src/lib.rs", "caller", 1), &[(&target, 1)]);
    assert_eq!(waiting(layer, &caller), NOTHING);
    let cause = OverrideCause::ModuleConfigurationFile("app/Cargo.toml".into());
    assert_reference_override(root, layer, &caller, cause);
}

#[test]
fn zit_cargo_config_override_survives_parent_move() {
    run_case(
        "zit_cargo_config_override_survives_parent_move",
        &[("Cargo.toml", "[workspace]\nmembers = [\"app\", \"libone\", \"libtwo\"]\n"),
          ("app/Cargo.toml", "[package]\nname = \"app\"\n"),
          ("app/src/lib.rs", "pub fn caller() { libone::foo(); }\n"),
          ("libone/Cargo.toml", "[package]\nname = \"libone\"\n"),
          ("libone/src/lib.rs", "pub fn foo() {}\n"),
          ("libtwo/Cargo.toml", "[package]\nname = \"libtwo\"\n"),
          ("libtwo/src/lib.rs", "pub fn foo() {}\n"),
          ("other.rs", "pub fn other() {}\n")],
        &[("app/Cargo.toml", "[package]\nname = \"app\"\n[dependencies]\nlibone = { path = \"../libone\" }\n")],
        |root| write(root, "other.rs", "pub fn other() { let x = 1; }\n"),
        assert_dependency_override,
        assert_dependency_override,
    );
}

#[test]
fn zit_inherited_tsconfig_path_mapping_changes() {
    run_case(
        "zit_inherited_tsconfig_path_mapping_changes",
        &[("tsconfig.json", "{\"compilerOptions\":{\"baseUrl\":\".\",\"paths\":{\"@lib\":[\"v1\"]}}}\n"),
          ("v1.ts", "export function foo() {}\n"),
          ("caller.ts", "import { foo } from '@lib';\nexport function caller() { foo(); }\n")],
        &[("v2.ts", "export function foo() {}\n")],
        |root| write(root, "tsconfig.json",
            "{\"compilerOptions\":{\"baseUrl\":\".\",\"paths\":{\"@lib\":[\"v2\"]}}}\n"),
        |root, layer| {
            node(layer, "v2.ts", "foo", 1);
            for store in [root, layer] {
                let caller = node(store, "caller.ts", "caller", 2);
                assert_calls(store, &caller, &[(&node(store, "v1.ts", "foo", 1), 2)]);
                assert_eq!(waiting(store, &caller), NOTHING);
            }
        },
        |root, layer| {
            let below = node(root, "caller.ts", "caller", 2);
            assert_calls(root, &below, &[(&node(root, "v1.ts", "foo", 1), 2)]);
            assert_eq!(waiting(root, &below), NOTHING);
            let caller = node(layer, "caller.ts", "caller", 2);
            let foo = node(layer, "v2.ts", "foo", 1);
            assert_calls(layer, &caller, &[(&foo, 2)]);
            let imports = layer.edges_out_of(&["file:caller.ts"], &[::shared::EdgeKind::Imports]).unwrap();
            let targets: Vec<_> = imports.iter().map(|edge| (edge.target.as_str(), edge.line, edge.column)).collect();
            assert_eq!(targets, [(foo.id.as_str(), Some(1), Some(9))]);
            assert_eq!(waiting(layer, &caller), NOTHING);
        },
    );
}

#[test]
fn zit_new_index_module_binds_layer_importer() {
    run_case(
        "zit_new_index_module_binds_layer_importer",
        &[("src/caller.ts", "export function caller() {}\n"),
          ("src/other.ts", "export function other() {}\n")],
        &[("src/caller.ts", "import { foo } from './foo';\nexport function caller() { foo(); }\n")],
        |root| write(root, "src/foo/index.ts", "export function foo() {}\n"),
        |root, layer| {
            let below = node(root, "src/caller.ts", "caller", 1);
            assert_calls(root, &below, &[]);
            assert_eq!(waiting(root, &below), NOTHING);
            let caller = node(layer, "src/caller.ts", "caller", 2);
            assert_calls(layer, &caller, &[]);
            assert_eq!(waiting(layer, &caller), [("foo".to_string(), 2)]);
        },
        |root, layer| {
            node(root, "src/foo/index.ts", "foo", 1);
            let below = node(root, "src/caller.ts", "caller", 1);
            assert_calls(root, &below, &[]);
            assert_eq!(waiting(root, &below), NOTHING);
            let caller = node(layer, "src/caller.ts", "caller", 2);
            assert_calls(layer, &caller, &[(&node(layer, "src/foo/index.ts", "foo", 1), 2)]);
            assert_eq!(waiting(layer, &caller), NOTHING);
        },
    );
}

fn assert_barrel(root: &Store, layer: &Store) {
    for (store, target_line) in [(root, 1), (layer, 2)] {
        let caller = node(store, "src/caller.ts", "caller", 2);
        assert_calls(store, &caller, &[(&node(store, "src/foo.ts", "foo", target_line), 2)]);
        assert_eq!(waiting(store, &caller), NOTHING);
    }
}

#[test]
fn zit_reexport_through_barrel() {
    run_case(
        "zit_reexport_through_barrel",
        &[("src/foo.ts", "export function foo() {}\n"),
          ("src/index.ts", "export { foo } from './foo';\n"),
          ("src/caller.ts", "import { foo } from './index';\nexport function caller() { foo(); }\n")],
        &[("src/foo.ts", "\nexport function foo() {}\n")],
        |root| write(root, "src/caller.ts",
            "import { foo } from './index';\nexport function caller() { foo(); }\nexport function extra() {}\n"),
        assert_barrel,
        |root, layer| {
            node(root, "src/caller.ts", "extra", 3);
            node(layer, "src/caller.ts", "extra", 3);
            assert_barrel(root, layer);
        },
    );
}

fn assert_chain(root: &Store, layer: &Store, send_line: u32) {
    for store in [root, layer] {
        let invoke = node(store, "use.py", "invoke", 3);
        let factory = node(store, "factory.py", "make_client", 9);
        let send = node(store, "factory.py", "send", send_line);
        assert_calls(store, &invoke, &[(&factory, 4), (&send, 4)]);
        assert_eq!(waiting(store, &invoke), NOTHING);
    }
}

#[test]
fn zit_return_type_change_under_chained_call() {
    run_case(
        "zit_return_type_change_under_chained_call",
        &[("factory.py", "class Client:\n    def send(self):\n        pass\n\nclass Other:\n    def send(self):\n        pass\n\ndef make_client() -> Client:\n    return Client()\n"),
          ("use.py", "from factory import make_client\n\ndef invoke():\n    make_client().send()\n")],
        &[("local.py", "def local():\n    pass\n")],
        |root| write(root, "factory.py",
            "class Client:\n    def send(self):\n        pass\n\nclass Other:\n    def send(self):\n        pass\n\ndef make_client() -> Other:\n    return Other()\n"),
        |root, layer| assert_chain(root, layer, 2),
        |root, layer| assert_chain(root, layer, 6),
    );
}

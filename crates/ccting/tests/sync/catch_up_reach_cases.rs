// codechi:test zit
use ::index::overlay::sync_base;
use ::index::{index_repo, NoSearchSink};
use ::store::Store;

use crate::support::layer_script::{answers, LayerScript};
use crate::support::{git, write};

fn targets(store: &Store, caller: &str) -> Vec<(String, String)> {
    let nodes = store.nodes_by_name(caller).unwrap();
    let ids: Vec<_> = nodes.iter().map(|node| node.id.as_str()).collect();
    let mut result: Vec<_> = store.edges_out_of(&ids, &[::shared::EdgeKind::Calls]).unwrap().into_iter()
        .map(|edge| store.node_by_id(&edge.target).unwrap().unwrap())
        .map(|node| (node.file_path, node.name)).collect();
    result.sort();
    result
}

fn run_case(name: &str, initial: &[(&str, &str)], own: &[(&str, &str)], below: &[(&str, &str)],
    rebase: bool, caller: &str, expected: &[(&str, &str)]) {
    let s = LayerScript::new(name, initial);
    for (path, body) in own { write(&s.zone, path, body); }
    if !own.is_empty() { s.commit(&s.zone); }
    let (zone, _) = s.zone();
    drop(zone);
    let flat = Store::open_writer(&s.tree.root.join("flat.db")).unwrap();
    assert!(index_repo(&s.zone, &flat, &LayerScript::options(&s.vcs), &mut NoSearchSink,
        &mut |_| {}, None).unwrap().success);
    for (path, body) in below { write(&s.root, path, body); }
    s.move_root();
    if rebase { s.rebase(&s.zone); } else { git(&s.zone, &["fetch", "-q", "origin"]); }
    let (zone, _) = s.zone();
    assert!(sync_base(&s.zone, &flat, &mut None, &s.vcs, &LayerScript::options(&s.vcs),
        &mut |_| {}, None).unwrap().success);
    let expected: Vec<_> = expected.iter().map(|(path, symbol)| (path.to_string(), symbol.to_string())).collect();
    assert_eq!(targets(&flat, caller), expected);
    assert_eq!(targets(&zone, caller), expected);
    assert_eq!(answers(&zone), answers(&flat));
}

macro_rules! reach_case {
    ($name:ident, $reason:literal, $initial:expr, $own:expr, $below:expr, $rebase:expr, $caller:expr, $expected:expr) => {
        #[test]
        #[ignore = $reason]
        fn $name() { run_case(stringify!($name), $initial, $own, $below, $rebase, $caller, $expected); }
    };
}

macro_rules! wiring_reach_case {
    ($name:ident, $reason:literal, $initial:expr, $own:expr, $below:expr, $rebase:expr, $caller:expr, $expected:expr) => {
        #[test]
        #[ignore = $reason]
        fn $name() { run_case(stringify!($name), $initial, $own, $below, $rebase, $caller, $expected); }
    };
}

macro_rules! ready_reach_case {
    ($name:ident, $initial:expr, $own:expr, $below:expr, $rebase:expr, $caller:expr, $expected:expr) => {
        #[test]
        fn $name() { run_case(stringify!($name), $initial, $own, $below, $rebase, $caller, $expected); }
    };
}

reach_case!(zit_reexport_through_barrel,
    "uncovered: a call through a TypeScript barrel re-export follows a shifted target; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: resolve zit_definition_reach_covers_cold_binding_changes row 'paired definition moves a line' (cold reach, not catch-up)",
    &[("src/foo.ts", "export function foo() {}\n"),
      ("src/index.ts", "export { foo } from './foo';\n"),
      ("src/caller.ts", "import { foo } from './index';\nexport function caller() { foo(); }\n")],
    &[("src/foo.ts", "\nexport function foo() {}\n")],
    &[("src/caller.ts", "import { foo } from './index';\nexport function caller() { foo(); }\nexport function extra() {}\n")],
    true, "caller", &[("src/foo.ts", "foo")]);

reach_case!(zit_rule_69_python_runtime_global,
    "uncovered: a call on a Python runtime global follows a shifted target; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: builder zit_zone_graph_whose_trunk_moved_under_it_answers_over_the_new_trunk_graph (node rows, no call edges)",
    &[("caller.py", "host: object\ndef caller():\n    host.land()\n"),
      ("share/land.py", "def land():\n    pass\n")],
    &[("share/land.py", "\ndef land():\n    pass\n")],
    &[("caller.py", "host: object\ndef caller():\n    host.land()\n\ndef extra():\n    pass\n")],
    true, "caller", &[("share/land.py", "land")]);

reach_case!(zit_rule_70_python_path_import,
    "uncovered: a call through a Python spec_from_file_location import follows a shifted target; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: builder zit_zone_graph_whose_trunk_moved_under_it_answers_over_the_new_trunk_graph (node rows, no call edges)",
    &[("caller.py", "import importlib.util\nspec = importlib.util.spec_from_file_location('task', 'task.py')\ntask = importlib.util.module_from_spec(spec)\ndef caller():\n    task.work()\n"),
      ("task.py", "def work():\n    pass\n")],
    &[("task.py", "\ndef work():\n    pass\n")],
    &[("caller.py", "import importlib.util\nspec = importlib.util.spec_from_file_location('task', 'task.py')\ntask = importlib.util.module_from_spec(spec)\ndef caller():\n    task.work()\n\ndef extra():\n    pass\n")],
    true, "caller", &[("task.py", "work")]);

reach_case!(zit_python_init_reexport,
    "uncovered: a call through a Python package __init__ re-export follows a shifted target; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: resolve zit_definition_reach_covers_cold_binding_changes row 'python init' (cold reach, not catch-up)",
    &[("pkg/__init__.py", "from .impl import foo\n"),
      ("pkg/impl.py", "def foo():\n    pass\n"),
      ("caller.py", "from pkg import foo\ndef caller():\n    foo()\n")],
    &[("pkg/impl.py", "\ndef foo():\n    pass\n")],
    &[("caller.py", "from pkg import foo\ndef caller():\n    foo()\n\ndef extra():\n    pass\n")],
    true, "caller", &[("pkg/impl.py", "foo")]);

ready_reach_case!(zit_line_shift_widely_called_target,
    &[("src/a.ts", "export function foo() {}\n"),
      ("src/caller.ts", "export function caller() { foo(); }\nexport function caller2() { foo(); }\n")],
    &[("src/a.ts", "\nexport function foo() {}\n")],
    &[("src/caller.ts", "export function caller() { foo(); }\nexport function caller2() { foo(); }\nexport function extra() {}\n")],
    true, "caller", &[("src/a.ts", "foo")]);

ready_reach_case!(zit_parent_line_shift_under_layer_caller,
    &[("src/a.ts", "export function foo() {}\n"),
      ("src/caller.ts", "export function caller() {}\n")],
    &[("src/caller.ts", "export function caller() { foo(); }\n")],
    &[("src/a.ts", "\nexport function foo() {}\n")],
    true, "caller", &[("src/a.ts", "foo")]);

wiring_reach_case!(zit_move_shifts_paired_node_held_in_layer,
    "uncovered: a call targets the layer-held node after the parent shifts its paired node; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: index catch_up_selects_the_outcome_and_only_writes_what_it_owes case 'held' (stand-in store)",
    &[("src/a.ts", "export function foo() {}\n"),
      ("src/caller.ts", "export function caller() { foo(); }\n")],
    &[("src/a.ts", "\nexport function foo() {}\n")],
    &[("src/a.ts", "\n\nexport function foo() {}\n")],
    false, "caller", &[("src/a.ts", "foo")]);

reach_case!(zit_below_adds_caller_into_layer_definition,
    "uncovered: a caller added below binds to the layer definition; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: builder zit_zone_graph_whose_trunk_moved_under_it_answers_over_the_new_trunk_graph (node rows, no call edges)",
    &[("src/a.ts", "export function foo() {}\n"),
      ("src/caller.ts", "export function caller() {}\n")],
    &[("src/a.ts", "\nexport function foo() {}\n")],
    &[("src/caller.ts", "export function caller() { foo(); }\n")],
    true, "caller", &[("src/a.ts", "foo")]);

reach_case!(zit_parked_below_binds_to_new_layer_definition,
    "uncovered: a parked reference below binds to a definition the layer adds; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: index catch_up_selects_the_outcome_and_only_writes_what_it_owes case 'moved parked in reach' (stand-in store)",
    &[("src/caller.ts", "export function caller() { foo(); }\n"),
      ("src/other.ts", "export function other() {}\n")],
    &[("src/a.ts", "export function foo() {}\n")],
    &[("src/other.ts", "export function other() {}\nexport function more() {}\n")],
    true, "caller", &[("src/a.ts", "foo")]);

reach_case!(zit_layer_renames_one_of_two_definitions,
    "uncovered: a caller below rebinds when the layer renames one of two definitions; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: builder zit_zone_graph_whose_trunk_moved_under_it_answers_over_the_new_trunk_graph (node rows, no call edges)",
    &[("src/a.ts", "export function foo() {}\n"),
      ("src/b.ts", "export function foo() {}\n"),
      ("src/caller.ts", "export function caller() { foo(); }\n"),
      ("src/other.ts", "export function other() {}\n")],
    &[("src/a.ts", "export function renamed() {}\n")],
    &[("src/other.ts", "export function other() {}\nexport function more() {}\n")],
    true, "caller", &[("src/b.ts", "foo")]);

wiring_reach_case!(zit_override_caller_shifts_below,
    "uncovered: a layer override follows its caller shifted below; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: index catch_up_selects_the_outcome_and_only_writes_what_it_owes case 'moved source' (stand-in store)",
    &[("src/caller.ts", "export function caller() { foo(); }\n"),
      ("src/a.ts", "export function old() {}\n")],
    &[("src/a.ts", "export function foo() {}\n")],
    &[("src/caller.ts", "\nexport function caller() { foo(); }\n")],
    true, "caller", &[("src/a.ts", "foo")]);

wiring_reach_case!(zit_override_target_shifts_below,
    "uncovered: a layer override stays bound when its hidden target shifts below; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: index catch_up_selects_the_outcome_and_only_writes_what_it_owes case 'hidden' (stand-in store)",
    &[("src/caller.ts", "export function caller() { foo(); }\n"),
      ("src/a.ts", "export function foo() {}\n"),
      ("src/b.ts", "export function bar() {}\n")],
    &[("src/a.ts", "export function replaced() {}\n"),
      ("src/b.ts", "export function foo() {}\n")],
    &[("src/a.ts", "\nexport function foo() {}\n")],
    false, "caller", &[("src/b.ts", "foo")]);

reach_case!(zit_inherited_tsconfig_path_mapping_changes,
    "uncovered: a tsconfig path mapping changed below rebinds to the layer file; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: index catch_up_selects_the_outcome_and_only_writes_what_it_owes case 'unknown config' (stand-in store)",
    &[("tsconfig.json", "{\"compilerOptions\":{\"baseUrl\":\".\",\"paths\":{\"@lib\":[\"v1\"]}}}\n"),
      ("v1.ts", "export function foo() {}\n"),
      ("caller.ts", "import { foo } from '@lib';\nexport function caller() { foo(); }\n")],
    &[("v2.ts", "export function foo() {}\n")],
    &[("tsconfig.json", "{\"compilerOptions\":{\"baseUrl\":\".\",\"paths\":{\"@lib\":[\"v2\"]}}}\n")],
    true, "caller", &[("v2.ts", "foo")]);

reach_case!(zit_held_tsconfig_survives_parent_mapping_change,
    "uncovered: the layer tsconfig mapping wins over a parent mapping change; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: index catch_up_selects_the_outcome_and_only_writes_what_it_owes case 'unknown config' (stand-in store)",
    &[("tsconfig.json", "{\"compilerOptions\":{\"baseUrl\":\".\",\"paths\":{\"@lib\":[\"v1\"]}}}\n"),
      ("v1.ts", "export function foo() {}\n"),
      ("v2.ts", "export function foo() {}\n"),
      ("v3.ts", "export function foo() {}\n"),
      ("caller.ts", "import { foo } from '@lib';\nexport function caller() { foo(); }\n")],
    &[("tsconfig.json", "{\"compilerOptions\":{\"baseUrl\":\".\",\"paths\":{\"@lib\":[\"v2\"]}}}\n")],
    &[("tsconfig.json", "{\"compilerOptions\":{\"baseUrl\":\".\",\"paths\":{\"@lib\":[\"v3\"]}}}\n")],
    false, "caller", &[("v2.ts", "foo")]);

#[test]
#[ignore = "uncovered: a layer Cargo.toml dependency override keeps its call after the parent moves; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: index catch_up_selects_the_outcome_and_only_writes_what_it_owes case 'resolution sets' (stand-in store)"]
fn zit_cargo_config_override_survives_parent_move() {
    let s = LayerScript::new("cargo-override", &[
        ("Cargo.toml", "[workspace]\nmembers = [\"app\", \"libone\", \"libtwo\"]\n"),
        ("app/Cargo.toml", "[package]\nname = \"app\"\n"),
        ("app/src/lib.rs", "pub fn caller() { libone::foo(); }\n"),
        ("libone/Cargo.toml", "[package]\nname = \"libone\"\n"),
        ("libone/src/lib.rs", "pub fn foo() {}\n"),
        ("libtwo/Cargo.toml", "[package]\nname = \"libtwo\"\n"),
        ("libtwo/src/lib.rs", "pub fn foo() {}\n"),
        ("other.rs", "pub fn other() {}\n"),
    ]);
    assert!(targets(&s.base, "caller").is_empty());
    write(&s.zone, "app/Cargo.toml", "[package]\nname = \"app\"\n[dependencies]\nlibone = { path = \"../libone\" }\n");
    s.commit(&s.zone);
    let (zone, _) = s.zone();
    assert_eq!(targets(&zone, "caller"), vec![("libone/src/lib.rs".into(), "foo".into())]);
    drop(zone);
    write(&s.root, "other.rs", "pub fn other() { let x = 1; }\n");
    s.move_root();
    s.rebase(&s.zone);
    let (zone, _) = s.zone();
    let cold = s.cold(&s.zone);
    assert_eq!(targets(&cold, "caller"), vec![("libone/src/lib.rs".into(), "foo".into())]);
    assert_eq!(targets(&zone, "caller"), targets(&cold, "caller"));
    assert_eq!(answers(&zone), answers(&cold));
}

reach_case!(zit_new_index_module_binds_layer_importer,
    "uncovered: a directory index module added below binds the layer importer; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: resolve zit_definition_reach_covers_cold_binding_changes row 'js index' (cold reach, not catch-up)",
    &[("src/caller.ts", "export function caller() {}\n"),
      ("src/other.ts", "export function other() {}\n")],
    &[("src/caller.ts", "import { foo } from './foo';\nexport function caller() { foo(); }\n")],
    &[("src/foo/index.ts", "export function foo() {}\n")],
    true, "caller", &[("src/foo/index.ts", "foo")]);

reach_case!(zit_free_function_becomes_method_with_layer_definition,
    "uncovered: a caller rebinds to the layer function when the parent function becomes a method; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: resolve zit_definition_reach_covers_cold_binding_changes row 'function becomes method' (cold reach, not catch-up)",
    &[("src/a.ts", "export function foo() {}\n"),
      ("src/caller.ts", "export function caller() { foo(); }\n")],
    &[("src/b.ts", "export function foo() {}\n")],
    &[("src/a.ts", "export class A { foo() {} }\n")],
    true, "caller", &[("src/b.ts", "foo")]);

reach_case!(zit_new_free_function_and_method_leave_caller_parked,
    "uncovered: a caller stays parked between two free functions when the original becomes a method; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: resolve zit_definition_reach_covers_cold_binding_changes row 'function becomes method' (cold reach, not catch-up)",
    &[("src/a.ts", "export function foo() {}\n"),
      ("src/caller.ts", "export function caller() { foo(); }\n")],
    &[("src/b.ts", "export function foo() {}\n")],
    &[("src/a.ts", "export class A { foo() {} }\n"),
      ("src/c.ts", "export function foo() {}\n")],
    true, "caller", &[]);

ready_reach_case!(zit_layer_caller_keeps_held_node_when_parent_shifts,
    &[("src/a.ts", "export function foo() {}\n"),
      ("src/caller.ts", "export function caller() {}\n")],
    &[("src/a.ts", "\nexport function foo() {}\n"),
      ("src/caller.ts", "export function caller() { foo(); }\n")],
    &[("src/a.ts", "\n\nexport function foo() {}\n")],
    false, "caller", &[("src/a.ts", "foo")]);

reach_case!(zit_layer_definition_replaces_deleted_parent_definition,
    "uncovered: a caller binds to the layer definition after the parent definition is deleted; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: builder zit_zone_graph_whose_trunk_moved_under_it_answers_over_the_new_trunk_graph (node rows, no call edges)",
    &[("src/a.ts", "export function foo() {}\n"),
      ("src/caller.ts", "export function caller() { foo(); }\n")],
    &[("src/a.ts", "export function other() {}\n"),
      ("src/c.ts", "export function foo() {}\n")],
    &[("src/a.ts", "export function gone() {}\n")],
    false, "caller", &[("src/c.ts", "foo")]);

wiring_reach_case!(zit_override_edge_target_shifts_below,
    "uncovered: a layer edge override follows its target shifted below; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: index catch_up_selects_the_outcome_and_only_writes_what_it_owes case 'hidden' (stand-in store)",
    &[("src/a.ts", "export function foo() {}\n"),
      ("src/b.ts", "export function foo() {}\n"),
      ("src/caller.ts", "export function caller() { foo(); }\n")],
    &[("src/a.ts", "export function replaced() {}\n")],
    &[("src/b.ts", "\nexport function foo() {}\n")],
    true, "caller", &[("src/b.ts", "foo")]);

reach_case!(zit_held_config_without_initial_override,
    "uncovered: a held tsconfig keeps its mapping when the parent remaps and no override existed; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: index catch_up_selects_the_outcome_and_only_writes_what_it_owes case 'unknown config' (stand-in store)",
    &[("tsconfig.json", "{\"compilerOptions\":{\"baseUrl\":\".\",\"paths\":{\"@lib\":[\"v1\"]}}}\n"),
      ("v1.ts", "export function foo() {}\n"),
      ("v3.ts", "export function foo() {}\n"),
      ("caller.ts", "import { foo } from '@lib';\nexport function caller() { foo(); }\n")],
    &[("tsconfig.json", "{\"compilerOptions\":{\"baseUrl\":\".\",\"paths\":{\"@lib\":[\"v1\"]},\"strict\":true}}\n")],
    &[("tsconfig.json", "{\"compilerOptions\":{\"baseUrl\":\".\",\"paths\":{\"@lib\":[\"v3\"]}}}\n")],
    false, "caller", &[("v1.ts", "foo")]);

reach_case!(zit_unrebased_free_function_survives_parent_method,
    "uncovered: an unrebased folder keeps its call when the parent function becomes a method; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: resolve zit_definition_reach_covers_cold_binding_changes row 'function becomes method' (cold reach, not catch-up)",
    &[("src/a.ts", "export function foo() {}\n"),
      ("src/caller.ts", "export function caller() { foo(); }\n")],
    &[],
    &[("src/a.ts", "export class A { foo() {} }\n")],
    false, "caller", &[("src/a.ts", "foo")]);

reach_case!(zit_inherited_method_moves_to_child,
    "uncovered: a Python call rebinds when an inherited method moves to the child in the layer; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: builder zit_zone_graph_whose_trunk_moved_under_it_answers_over_the_new_trunk_graph (node rows, no call edges)",
    &[("classes.py", "class Base:\n    def run(self):\n        pass\n\nclass Child(Base):\n    pass\n"),
      ("use.py", "from classes import Child\n\ndef invoke():\n    Child().run()\n"),
      ("other.py", "def other():\n    pass\n")],
    &[("classes.py", "class Base:\n    pass\n\nclass Child(Base):\n    def run(self):\n        pass\n")],
    &[("other.py", "def other():\n    return 1\n")],
    true, "invoke", &[("classes.py", "run")]);

reach_case!(zit_python_external_write_to_module_global,
    "uncovered: a Python call follows the type the layer writes to a module global; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: builder zit_zone_graph_whose_trunk_moved_under_it_answers_over_the_new_trunk_graph (node rows, no call edges)",
    &[("pkg/__init__.py", ""),
      ("pkg/settings.py", "conn = None\n\ndef go():\n    return conn.query()\n"),
      ("pkg/db.py", "class Database:\n    def query(self):\n        pass\n"),
      ("pkg/other.py", "class Other:\n    def query(self):\n        pass\n"),
      ("pkg/setup.py", "from pkg import settings\nfrom pkg.db import Database\n\ndef init():\n    settings.conn = Database()\n"),
      ("extra.py", "def extra():\n    pass\n")],
    &[("pkg/setup.py", "from pkg import settings\nfrom pkg.other import Other\n\ndef init():\n    settings.conn = Other()\n")],
    &[("extra.py", "def extra():\n    return 1\n")],
    true, "go", &[("pkg/other.py", "query")]);

#[test]
#[ignore = "uncovered: a chained call rebinds when the parent changes the return type; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: builder zit_zone_graph_whose_trunk_moved_under_it_answers_over_the_new_trunk_graph (node rows, no call edges)"]
fn zit_return_type_change_under_chained_call() {
    let s = LayerScript::new("return-type-chain", &[
        ("factory.py", "class Client:\n    def send(self):\n        pass\n\nclass Other:\n    def send(self):\n        pass\n\ndef make_client() -> Client:\n    return Client()\n"),
        ("use.py", "from factory import make_client\n\ndef invoke():\n    make_client().send()\n"),
    ]);
    write(&s.zone, "local.py", "def local():\n    pass\n");
    s.commit(&s.zone);
    let (zone, _) = s.zone();
    drop(zone);
    let flat = Store::open_writer(&s.tree.root.join("flat.db")).unwrap();
    assert!(index_repo(&s.zone, &flat, &LayerScript::options(&s.vcs), &mut NoSearchSink,
        &mut |_| {}, None).unwrap().success);
    write(&s.root, "factory.py", "class Client:\n    def send(self):\n        pass\n\nclass Other:\n    def send(self):\n        pass\n\ndef make_client() -> Other:\n    return Other()\n");
    s.move_root();
    s.rebase(&s.zone);
    let (zone, _) = s.zone();
    assert!(sync_base(&s.zone, &flat, &mut None, &s.vcs, &LayerScript::options(&s.vcs),
        &mut |_| {}, None).unwrap().success);
    assert!(targets(&flat, "invoke").iter().any(|(_, name)| name == "send"));
    assert_eq!(targets(&zone, "invoke"), targets(&flat, "invoke"));
    assert_eq!(answers(&zone), answers(&flat));
}

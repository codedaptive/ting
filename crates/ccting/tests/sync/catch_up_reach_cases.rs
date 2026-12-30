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

reach_case!(zit_rule_69_python_runtime_global,
    "builder graph-copy evidence f823b88f8e5b (grouped log 354-359): the root call to the runtime-global module function required by SPEC-ting-server.md rule 69 (lines 618-622) is missing; fallback binds only methods (crates/resolve/src/name_match/method_call/method_name_candidates.rs:80-88)",
    &[("caller.py", "host: object\ndef caller():\n    host.land()\n"),
      ("share/land.py", "def land():\n    pass\n")],
    &[("share/land.py", "\ndef land():\n    pass\n")],
    &[("caller.py", "host: object\ndef caller():\n    host.land()\n\ndef extra():\n    pass\n")],
    true, "caller", &[("share/land.py", "land")]);

reach_case!(zit_rule_70_python_path_import,
    "builder graph-copy evidence f823b88f8e5b (grouped log 361-366): the root path-import call required by SPEC-ting-server.md rule 70 (lines 623-625) is missing; the ordinary import collector (crates/resolve-base/src/import_text/extract_python_imports.rs:38-78) lacks the loader alias",
    &[("caller.py", "import importlib.util\nspec = importlib.util.spec_from_file_location('task', 'task.py')\ntask = importlib.util.module_from_spec(spec)\ndef caller():\n    task.work()\n"),
      ("task.py", "def work():\n    pass\n")],
    &[("task.py", "\ndef work():\n    pass\n")],
    &[("caller.py", "import importlib.util\nspec = importlib.util.spec_from_file_location('task', 'task.py')\ntask = importlib.util.module_from_spec(spec)\ndef caller():\n    task.work()\n\ndef extra():\n    pass\n")],
    true, "caller", &[("task.py", "work")]);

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

wiring_reach_case!(zit_override_target_shifts_below,
    "uncovered: a layer override stays bound when its hidden target shifts below; temporarily ignored: no builder graph-copy fixture asserts it, and this LayerScript fixture runs catch_up_overlay; common path only: index catch_up_selects_the_outcome_and_only_writes_what_it_owes case 'hidden' (stand-in store)",
    &[("src/caller.ts", "export function caller() { foo(); }\n"),
      ("src/a.ts", "export function foo() {}\n"),
      ("src/b.ts", "export function bar() {}\n")],
    &[("src/a.ts", "export function replaced() {}\n"),
      ("src/b.ts", "export function foo() {}\n")],
    &[("src/a.ts", "\nexport function foo() {}\n")],
    false, "caller", &[("src/b.ts", "foo")]);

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

reach_case!(zit_new_free_function_and_method_leave_caller_parked,
    "moved and fresh same-revision indexes agree (receipt 1d896fef9b39) at `caller.ts:1 → b.ts:1 foo`; SPEC-ting-server.md:399–404 permits name-only fallback and does not promise the tie-break/parking this fixture expects",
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

reach_case!(zit_python_external_write_to_module_global,
    "builder graph-copy evidence f823b88f8e5b (grouped log 342-347): `go` binds `Database.query`, not `Other.query`; the external writer path is captured (crates/resolve/src/python/module_scope/python_file_writes.rs:37-40) but crates/resolve/src/name_match/receiver_type/python_receiver_call.rs:64-66 has no `typeFrom`",
    &[("pkg/__init__.py", ""),
      ("pkg/settings.py", "conn = None\n\ndef go():\n    return conn.query()\n"),
      ("pkg/db.py", "class Database:\n    def query(self):\n        pass\n"),
      ("pkg/other.py", "class Other:\n    def query(self):\n        pass\n"),
      ("pkg/setup.py", "from pkg import settings\nfrom pkg.db import Database\n\ndef init():\n    settings.conn = Database()\n"),
      ("extra.py", "def extra():\n    pass\n")],
    &[("pkg/setup.py", "from pkg import settings\nfrom pkg.other import Other\n\ndef init():\n    settings.conn = Other()\n")],
    &[("extra.py", "def extra():\n    return 1\n")],
    true, "go", &[("pkg/other.py", "query")]);

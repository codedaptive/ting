// codechi:test rit
//! The const-alias synthesis pass on a real store (`support::synth_index`): a module-level const (or `let`, `var`)
//! whose initializer only names a function (`a.f`, `cond ? a.f : b.g`, `a.f ?? b.g`, `a.f as T`, a bare name) gets
//! a heuristic `calls` edge to each function it can hold, tagged `synthesizedBy: "const-alias"`; one that names data,
//! a class, a call, an unbound receiver or a package member gets none. Ported from fork 4fdda779
//! `__tests__/const-alias-flow.test.ts:118-483`. Each project runs the whole store entry once (`synthesize`, every
//! registered pass) and reads the stored edges back.
//!
//! Left out, each for its reason: the `aliasedPaths` table (:80-116), a unit test of the initializer reader, ported as
//! unit-test rows in `crates/resolve/src/synthesis/const_alias/aliased_paths_tests.rs`; the sync cases (:485-559),
//! sync's; the named-symbol flow (`resolveNamedSymbolFlow`) and `describeSynthesizedHop` assertions, the tools
//! crates'. Where the fork checks a flow, the test checks the stored edges that flow walks instead.

use ::shared::{EdgeKind, NodeKind, Provenance};

use super::support::synth_index::SynthIndex;

const PATHS: &str = "function validateString(value: string) { if (typeof value !== 'string') throw new Error('x'); }
export const win32 = {
  extname(path: string): string {
    validateString(path);
    return path;
  },
  sep: '\\\\',
};
export const posix = {
  extname(path: string): string {
    validateString(path);
    return path;
  },
  sep: '/',
};
const isWin = false;
export const extname = (isWin ? win32.extname : posix.extname);
";

const MIME: &str = "import { extname } from './path';
export function getMime(path: string) {
  return extname(path);
}
";

/// A project indexed, resolved and synthesized: the whole store entry, once.
fn synthesized(files: &[(&str, &str)]) -> SynthIndex {
    let p = SynthIndex::new(files, true);
    p.synthesize();
    p
}

fn is_const_alias(e: &::shared::Edge) -> bool {
    e.metadata
        .as_ref()
        .and_then(|m| m.get("synthesizedBy"))
        .and_then(|v| v.as_str())
        == Some("const-alias")
}

/// The constant or variable `name` declared in `file`.
fn alias_node(p: &SynthIndex, file: &str, name: &str) -> ::shared::Node {
    p.store()
        .nodes_by_file(file)
        .expect("read nodes")
        .into_iter()
        .find(|n| n.name == name && matches!(n.kind, NodeKind::Constant | NodeKind::Variable))
        .unwrap_or_else(|| panic!("{file}: no constant or variable {name}"))
}

/// What the alias `name` in `file` links on to: `<file>:<qualified name>`, sorted (the fork's `aliasTargets`).
fn alias_targets(p: &SynthIndex, file: &str, name: &str) -> Vec<String> {
    let alias = alias_node(p, file, name);
    let mut out: Vec<String> = p
        .store()
        .edges_out(&alias.id, &[])
        .expect("read edges")
        .iter()
        .filter(|e| is_const_alias(e))
        .map(|e| match p.store().node_by_id(&e.target).expect("read a node") {
            Some(t) => format!("{}:{}", t.file_path, t.qualified_name),
            None => format!("?{}", e.target),
        })
        .collect();
    out.sort();
    out
}

/// The targets of `node`'s stored `calls` edges as `<file>:<qualified name>`, sorted.
fn calls_of(p: &SynthIndex, node: &::shared::Node) -> Vec<String> {
    let mut out: Vec<String> = p
        .calls_out(&node.id)
        .iter()
        .filter_map(|e| p.store().node_by_id(&e.target).expect("read a node"))
        .map(|t| format!("{}:{}", t.file_path, t.qualified_name))
        .collect();
    out.sort();
    out
}

fn strings(xs: &[&str]) -> Vec<String> {
    xs.iter().map(|s| s.to_string()).collect()
}

/// Each `(file, name, expected targets)` row checked on its own, the name as the message.
fn assert_rows(p: &SynthIndex, rows: &[(&str, &str, &[&str])]) {
    for (file, name, expected) in rows {
        assert_eq!(alias_targets(p, file, name), strings(expected), "{file}: {name}");
    }
}

// fork const-alias-flow.test.ts:119 'links a conditional to both the members it can hold, and the flow carries on
// through it', and :156 'a flow keeps going when neither the const nor the member is one the query names', the second
// row: the same project with four namesake `extname` methods beside it. The flow (tools crates) is replaced by its
// stored edges: getMime calls the const, which links to both members, and each member calls validateString.
#[test]
fn zit_links_a_conditional_to_both_the_members_it_can_hold_and_the_flow_carries_on_through_it() {
    let others = "export class Other0 { extname() {} }\nexport class Other1 { extname() {} }\n\
export class Other2 { extname() {} }\nexport class Other3 { extname() {} }\n";
    let rows: [(&str, &[(&str, &str)]); 2] = [
        ("alone", &[("path.ts", PATHS), ("mime.ts", MIME)]),
        ("with namesakes", &[("path.ts", PATHS), ("mime.ts", MIME), ("others.ts", others)]),
    ];
    for (row, files) in rows {
        let p = synthesized(files);
        let get_mime = p.nodes_named("getMime", "mime.ts").remove(0);
        assert_eq!(calls_of(&p, &get_mime), strings(&["path.ts:extname"]), "{row}: getMime");
        assert_eq!(
            alias_targets(&p, "path.ts", "extname"),
            strings(&["path.ts:posix::extname", "path.ts:win32::extname"]),
            "{row}: extname"
        );
        for member in ["win32::extname", "posix::extname"] {
            let m = p.node(member, NodeKind::Function);
            assert_eq!(calls_of(&p, &m), strings(&["path.ts:validateString"]), "{row}: {member} -> validateString");
        }
    }
}

// fork const-alias-flow.test.ts:135 'keeps the import on the const, as #2945 left it'
#[test]
fn zit_keeps_the_import_on_the_const() {
    let p = synthesized(&[("path.ts", PATHS), ("mime.ts", MIME)]);
    let get_mime = p.nodes_named("getMime", "mime.ts").remove(0);
    let targets: Vec<_> = p.calls_out(&get_mime.id).iter()
        .map(|e| p.store().node_by_id(&e.target).expect("read node").expect("target node"))
        .map(|n| (n.kind, n.file_path, n.qualified_name))
        .collect();
    assert_eq!(targets, [(NodeKind::Constant, "path.ts".into(), "extname".into())]);
}

// fork const-alias-flow.test.ts:147 'says what bridged the hop, and where'. The `describeSynthesizedHop` summary is
// the tools crates' and is not checked; `via` (what it summarizes) is.
#[test]
fn zit_says_what_bridged_the_hop_and_where() {
    let p = synthesized(&[("path.ts", PATHS)]);
    let alias = alias_node(&p, "path.ts", "extname");
    assert_eq!(alias.kind, NodeKind::Constant);
    let heuristic: Vec<::shared::Edge> = p
        .store()
        .edges_out(&alias.id, &[])
        .expect("read edges")
        .into_iter()
        .filter(|e| e.provenance == Some(Provenance::Heuristic))
        .collect();
    assert!(!heuristic.is_empty(), "a heuristic edge out of extname");
    let registered_at = format!("path.ts:{}", alias.start_line);
    for edge in &heuristic {
        assert_eq!(edge.kind, EdgeKind::Calls);
        assert_eq!(edge.line, Some(alias.start_line));
        let m = edge.metadata.as_ref().expect("metadata");
        assert_eq!(m.get("synthesizedBy").and_then(|v| v.as_str()), Some("const-alias"));
        assert_eq!(m.get("registeredAt").and_then(|v| v.as_str()), Some(registered_at.as_str()));
        let via = m.get("via").and_then(|v| v.as_str());
        assert!(matches!(via, Some("win32.extname" | "posix.extname")), "via {via:?}");
    }
}

// fork const-alias-flow.test.ts:172 'links a plain alias, `??`, `||` and a cast'
#[test]
fn zit_links_a_plain_alias_nullish_or_and_a_cast() {
    let p = synthesized(&[(
        "m.ts",
        "export const a = { f() {}, g: () => 1, h: function () {} };
export const b = { f() {} };
export const plain = a.f;
export const nullish = a.g ?? b.f;
export const either = a.h || b.f;
export const cast = a.f as () => void;
",
    )]);
    assert_rows(
        &p,
        &[
            ("m.ts", "plain", &["m.ts:a::f"]),
            ("m.ts", "nullish", &["m.ts:a::g", "m.ts:b::f"]),
            ("m.ts", "either", &["m.ts:a::h", "m.ts:b::f"]),
            ("m.ts", "cast", &["m.ts:a::f"]),
        ],
    );
}

// fork const-alias-flow.test.ts:188 'links a member of an imported namespace, however deep'. The flow from `run`
// (tools crates) is replaced by the edge it starts on: run calls the const `chosen`.
#[test]
fn zit_links_a_member_of_an_imported_namespace_however_deep() {
    let p = synthesized(&[
        ("path.ts", PATHS),
        ("fns.ts", "export function join() {}\n"),
        (
            "use.ts",
            "import * as fns from './fns';
import * as paths from './path';
export const direct = fns.join;
export const deep = paths.win32.extname;
export const chosen = paths.extname;
export function run() { chosen('x'); }
",
        ),
    ]);
    assert_rows(
        &p,
        &[
            ("use.ts", "direct", &["fns.ts:join"]),
            ("use.ts", "deep", &["path.ts:win32::extname"]),
            // fork const-alias-flow.test.ts:204
            ("use.ts", "chosen", &["path.ts:extname"]),
        ],
    );
    let run = p.nodes_named("run", "use.ts").remove(0);
    assert_eq!(calls_of(&p, &run), strings(&["use.ts:chosen"]), "run -> chosen");
}

// fork const-alias-flow.test.ts:208 'links a member through a named import, a default import and a barrel'
#[test]
fn zit_links_a_member_through_a_named_import_a_default_import_and_a_barrel() {
    let p = synthesized(&[
        ("path.ts", PATHS),
        ("barrel.ts", "export * from './path';\n"),
        ("d.ts", "const api = { run() {} };\nexport default api;\n"),
        (
            "use.ts",
            "import { win32 as w } from './barrel';
import api from './d';
export const named = w.extname;
export const fromDefault = api.run;
",
        ),
    ]);
    assert_rows(
        &p,
        &[
            ("use.ts", "named", &["path.ts:win32::extname"]),
            ("use.ts", "fromDefault", &["d.ts:api::run"]),
        ],
    );
}

// fork const-alias-flow.test.ts:226 'links what a default import or a CommonJS require states'
#[test]
fn zit_links_what_a_default_import_or_a_commonjs_require_states() {
    let p = synthesized(&[
        ("stated.ts", "export function other() {}\nexport default function parse() {}\n"),
        ("barrel.ts", "export { default } from './stated';\n"),
        ("impl.js", "function impl() {}\nmodule.exports = impl;\n"),
        ("klass.js", "class K { static make() {} }\nmodule.exports = K;\n"),
        (
            "use.ts",
            "import parse from './stated';
import forwarded from './barrel';
export const direct = parse;
export const through = forwarded;
",
        ),
        (
            "use.js",
            "const impl = require('./impl');
const K = require('./klass');
const alias = impl;
const make = K.make;
module.exports = { alias, make };
",
        ),
    ]);
    assert_rows(
        &p,
        &[
            ("use.ts", "direct", &["stated.ts:parse"]),
            ("use.ts", "through", &["stated.ts:parse"]),
            ("use.js", "alias", &["impl.js:impl"]),
            ("use.js", "make", &["klass.js:K::make"]),
        ],
    );
}

// fork const-alias-flow.test.ts:257 'links a function an object only names, in its file or through an import'
#[test]
fn zit_links_a_function_an_object_only_names_in_its_file_or_through_an_import() {
    let p = synthesized(&[
        ("impl.ts", "export function load() {}\n"),
        (
            "api.ts",
            "import { load } from './impl';
function save() {}
export const api = { load, write: save };
export const fromImport = api.load;
export const fromFile = api.write;
",
        ),
    ]);
    assert_rows(
        &p,
        &[("api.ts", "fromImport", &["impl.ts:load"]), ("api.ts", "fromFile", &["api.ts:save"])],
    );
}

// fork const-alias-flow.test.ts:272 "links a class's static method and arrow, never an instance method"
#[test]
fn zit_links_a_class_s_static_method_and_arrow_never_an_instance_method() {
    let p = synthesized(&[
        (
            "m.ts",
            "export class C {
  static make() {}
  static arrow = () => 1;
  run() {}
}
export const make = C.make;
export const arrow = C.arrow;
export const run = C.run;
",
        ),
        ("use.ts", "import { C } from './m';\nexport const imported = C.make;\n"),
    ]);
    assert_rows(
        &p,
        &[
            ("m.ts", "make", &["m.ts:C::make"]),
            ("m.ts", "arrow", &["m.ts:C::arrow"]),
            ("m.ts", "run", &[]),
            ("use.ts", "imported", &["m.ts:C::make"]),
        ],
    );
}

// fork const-alias-flow.test.ts:293 'links a bare function name, in a conditional or alone, in its file or imported'
#[test]
fn zit_links_a_bare_function_name_in_a_conditional_or_alone_in_its_file_or_imported() {
    let p = synthesized(&[
        ("dev.ts", "export function devHandler() {}\n"),
        (
            "m.ts",
            "import { devHandler } from './dev';
function prodHandler() {}
const isDev = false;
export const handler = isDev ? devHandler : prodHandler;
export const renamed = prodHandler;
export const again = renamed;
",
        ),
    ]);
    assert_rows(
        &p,
        &[
            ("m.ts", "handler", &["dev.ts:devHandler", "m.ts:prodHandler"]),
            ("m.ts", "renamed", &["m.ts:prodHandler"]),
            ("m.ts", "again", &["m.ts:renamed"]),
        ],
    );
}

// fork const-alias-flow.test.ts:310 'reads a `let` and a `var`, and an initializer too long for the index to keep'
#[test]
fn zit_reads_a_let_and_a_var_and_an_initializer_too_long_for_the_index_to_keep() {
    let long = "a_condition_with_a_name_long_enough_to_push_the_initializer_past_what_the_index_keeps_of_it";
    let source = format!(
        "export const a = {{ f() {{}} }};
export const b = {{ g() {{}} }};
let viaLet = a.f;
var viaVar = b.g;
declare const {long}: boolean;
export const long = {long} ? a.f : b.g;
export const wrapped = {long}
  ? a.f
  : b.g;
export const closed = check(1) ? a.f : {long} ? b.g : a.f;
declare function check(n: number): boolean;
"
    );
    let p = synthesized(&[("m.ts", &source)]);
    assert_rows(
        &p,
        &[
            ("m.ts", "viaLet", &["m.ts:a::f"]),
            ("m.ts", "viaVar", &["m.ts:b::g"]),
            ("m.ts", "long", &["m.ts:a::f", "m.ts:b::g"]),
            ("m.ts", "wrapped", &["m.ts:a::f", "m.ts:b::g"]),
            ("m.ts", "closed", &["m.ts:a::f", "m.ts:b::g"]),
        ],
    );
}

// fork const-alias-flow.test.ts:335 'a member that is data'
#[test]
fn zit_a_member_that_is_data() {
    let p = synthesized(&[
        ("path.ts", PATHS),
        (
            "m.ts",
            "import { win32, posix } from './path';
export class C { static size = 3; width = 1; }
export enum Color { Red, Blue }
export const data = { count: 1, label: 'x', nested: { value: 2 } };
const isWin = false;
export const sep = isWin ? win32.sep : posix.sep;
export const size = C.size;
export const width = C.width;
export const red = Color.Red;
export const count = data.count ?? 0;
export const nested = data.nested.value;
export const missing = data.nothing;
export const flag = isWin;
",
        ),
    ]);
    for name in ["sep", "size", "width", "red", "count", "nested", "missing", "flag"] {
        assert_eq!(alias_targets(&p, "m.ts", name), Vec::<String>::new(), "{name}");
    }
}

// fork const-alias-flow.test.ts:358 'a const holding a class'
#[test]
fn zit_a_const_holding_a_class() {
    let p = synthesized(&[(
        "m.ts",
        "export class A { run() {} }
export class B { run() {} }
const isA = false;
export const Chosen = isA ? A : B;
",
    )]);
    assert_eq!(alias_targets(&p, "m.ts", "Chosen"), Vec::<String>::new());
}

// fork const-alias-flow.test.ts:369 'a const handing on another const that names no function'
#[test]
fn zit_a_const_handing_on_another_const_that_names_no_function() {
    let p = synthesized(&[(
        "m.ts",
        "export const size = 3;
export const data = { count: 1 };
export const first = data.count;
export const second = first;
export const third = size;
",
    )]);
    for name in ["first", "second", "third"] {
        assert_eq!(alias_targets(&p, "m.ts", name), Vec::<String>::new(), "{name}");
    }
}

// fork const-alias-flow.test.ts:381 'two consts that only name each other'
#[test]
fn zit_two_consts_that_only_name_each_other() {
    let p = synthesized(&[("m.ts", "export const a = b;\nexport const b = a;\n")]);
    for name in ["a", "b"] {
        assert_eq!(alias_targets(&p, "m.ts", name), Vec::<String>::new(), "{name}");
    }
}

// fork const-alias-flow.test.ts:391 'a receiver the file does not bind, whatever the project declares by that member
// name'
#[test]
fn zit_a_receiver_the_file_does_not_bind_whatever_the_project_declares_by_that_member_name() {
    let p = synthesized(&[
        (
            "other.ts",
            "export function keys() {}
export class Service { handler() {} }
export const config = { handler() {} };
",
        ),
        (
            "m.ts",
            "export const fromGlobal = Object.keys;
export const fromUnknown = settings.handler;
declare const settings: { handler(): void };
export const fromWindow = window.config.handler;
",
        ),
    ]);
    for name in ["fromGlobal", "fromUnknown", "fromWindow"] {
        assert_eq!(alias_targets(&p, "m.ts", name), Vec::<String>::new(), "{name}");
    }
}

// fork const-alias-flow.test.ts:406 "a default import the module doesn't state, where the resolver guesses at its
// first export"
#[test]
fn zit_a_default_import_the_module_doesn_t_state_where_the_resolver_guesses_at_its_first_export() {
    let p = synthesized(&[
        (
            "first-class.ts",
            "export class K { static make() {} }
declare function build(): unknown;
export default build();
",
        ),
        (
            "first-function.ts",
            "export function helper() {}
declare function build(): unknown;
export default build();
",
        ),
        ("exports.js", "exports.first = function () {};\nexports.second = function second() {};\n"),
        (
            "use.ts",
            "import client from './first-function';
import made from './first-class';
export const bare = client;
export const member = made.make;
",
        ),
        (
            "use.js",
            "const named = require('./exports');
const whole = named;
const second = named.second;
module.exports = { whole, second };
",
        ),
    ]);
    for (file, name) in [("use.ts", "bare"), ("use.ts", "member"), ("use.js", "whole"), ("use.js", "second")] {
        assert_eq!(alias_targets(&p, file, name), Vec::<String>::new(), "{file}: {name}");
    }
}

// fork const-alias-flow.test.ts:436 'a member of a package, with a namesake in the project'
#[test]
fn zit_a_member_of_a_package_with_a_namesake_in_the_project() {
    let p = synthesized(&[
        ("other.ts", "export function readFile() {}\n"),
        (
            "m.ts",
            "import * as fs from 'fs';
import { promises } from 'fs';
export const read = fs.readFile;
export const readAsync = promises.readFile;
",
        ),
    ]);
    for name in ["read", "readAsync"] {
        assert_eq!(alias_targets(&p, "m.ts", name), Vec::<String>::new(), "{name}");
    }
}

// fork const-alias-flow.test.ts:450 'a call, a bind or a new, which are other things'
#[test]
fn zit_a_call_a_bind_or_a_new_which_are_other_things() {
    let p = synthesized(&[(
        "m.ts",
        "export const a = { f() {} };
function make() { return a.f; }
export const called = a.f();
export const bound = a.f.bind(a);
export const built = make();
",
    )]);
    for name in ["called", "bound", "built"] {
        assert_eq!(alias_targets(&p, "m.ts", name), Vec::<String>::new(), "{name}");
    }
}

// fork const-alias-flow.test.ts:462 'a function-local const, which is no node to link'
#[test]
fn zit_a_function_local_const_which_is_no_node_to_link() {
    let p = synthesized(&[(
        "m.ts",
        "export const a = { f() {} };
export function run(a: { f(): void }) {
  const f = a.f;
  return f();
}
",
    )]);
    let run = p.nodes_named("run", "m.ts").remove(0);
    let heuristic: Vec<::shared::Edge> = p
        .store()
        .edges_out(&run.id, &[])
        .expect("read edges")
        .into_iter()
        .filter(|e| e.provenance == Some(Provenance::Heuristic))
        .collect();
    assert_eq!(heuristic, Vec::new());
}

// fork const-alias-flow.test.ts:475 "a generated bundle's aliases"
#[test]
fn zit_a_generated_bundle_s_aliases() {
    let p = synthesized(&[("app.min.js", "function b() {}\nvar a = b;\n")]);
    assert_eq!(alias_targets(&p, "app.min.js", "a"), Vec::<String>::new());
}


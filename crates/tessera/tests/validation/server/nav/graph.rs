// codechi:test rit
//! `callers`, `callees` and `impact` end to end through the binary (fork `codegraph.ts` at 4fdda779:2578-2865;
//! `cli-definition-grouping.test.ts`, `cli-truncation.test.ts`, `cli-no-color.test.ts`), and every numeric
//! flag value gives the fork's answer. Node ids and edges come from the owners (`lookup`, `GraphTraverser`) for the
//! same index; the text around them is the fork's, written out, except the unlinked-callers note of the `callers`
//! text answer, which is the MCP callers answer's, the empty-answer lines of `callers` and `callees` (rule 47) and the
//! edge-confidence line in the `impact` help (rule 51). SPEC-ting-server rules 45, 49 and 53 add lines and fields to
//! the `callers` and `impact` answers and change no entry: each answer is checked to carry them in their shape
//! (`end_block`, `fork_json`), and the rest is compared with the fork's.

use super::support::{ccting, Outcome, Project};
use crate::process_slot::process_slot;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::OnceLock;
use ::cli_support::UNICODE_GLYPHS as G;
use ::shared::test_support::TempDir;
use ::shared::{Edge, Node, PROGRAM_NAME};
use ::store::{location::database_path, Store};
use ::graph::graph::symbol_lookup::SymbolLookupHost;
use ::graph::graph::traversal::{CallSiteDirection, GraphTraverser};
use ::tool_support::project::IndexedProject;

const COMMANDS: [&str; 3] = ["callers", "callees", "impact"];

// ---- fixtures ----

/// The fork's definition-grouping project (`cli-definition-grouping.test.ts` beforeAll).
fn grouping() -> &'static Project {
    static P: OnceLock<Project> = OnceLock::new();
    P.get_or_init(|| {
        let mut files: Vec<(String, String)> = Vec::new();
        for (dir, helper) in [("a", "alpha"), ("b", "beta")] {
            files.push((format!("{dir}/{helper}.js"), format!("export function {helper}() {{ return 1; }}\n")));
            files.push((
                format!("{dir}/svc.js"),
                format!("import {{ {helper} }} from './{helper}.js';\nexport function handle() {{ return {helper}(); }}\n"),
            ));
            files.push((
                format!("{dir}/main.js"),
                format!("import {{ handle }} from './svc.js';\nexport function {dir}Main() {{ return handle(); }}\nexport function {dir}Entry() {{ return {dir}Main(); }}\n"),
            ));
            files.push((
                format!("{dir}/work.js"),
                format!("import {{ shared }} from '../shared.js';\nimport {{ {helper} }} from './{helper}.js';\nexport function work() {{ shared(); return {helper}(); }}\n"),
            ));
            files.push((
                format!("{dir}/work-caller.js"),
                format!("import {{ work }} from './work.js';\nexport function {dir}Worker() {{ work(); }}\n"),
            ));
        }
        files.push((
            "a/site-target.js".into(),
            "import { siteTarget as bTarget } from '../b/site-target.js';\nexport function siteTarget() {\n  siteTarget();\n  bTarget();\n}\n".into(),
        ));
        files.push(("b/site-target.js".into(), "export function siteTarget() {}\n".into()));
        files.push((
            "site-caller.js".into(),
            "import { siteTarget as aTarget } from './a/site-target.js';\nimport { siteTarget as bTarget } from './b/site-target.js';\nexport function siteCaller() {\n  aTarget();\n  bTarget();\n  aTarget();\n}\n".into(),
        ));
        files.push(("shared.js".into(), "export function shared() {}\n".into()));
        files.push((
            "both.js".into(),
            "import { work as aWork } from './a/work.js';\nimport { work as bWork } from './b/work.js';\nexport function both() { aWork(); bWork(); }\n".into(),
        ));
        files.push(("quiet-a.js".into(), "export function quiet() {}\n".into()));
        files.push((
            "quiet-b.js".into(),
            "import { alpha } from './a/alpha.js';\nexport function quiet() { alpha(); }\nexport function wake() { quiet(); }\n".into(),
        ));
        files.push((
            "scopes.ts".into(),
            [
                "function leftOnly() {}",
                "function rightOnly() {}",
                "export class Left { run() { leftOnly(); } }",
                "export class Right { run() { rightOnly(); } }",
            ]
            .join("\n"),
        ));
        files.push((
            "Overloads.java".into(),
            [
                "public class Overloads {",
                "  static String stringIdentity(String value) { return value; }",
                "  static int intIdentity(int value) { return value; }",
                "  public static String convert(String value) { return stringIdentity(value); }",
                "  public static int convert(int value) { return intIdentity(value); }",
                "  public static void convertCaller() { convert(1); convert(\"value\"); }",
                "}",
            ]
            .join("\n"),
        ));
        for i in 0..55 {
            files.push((
                format!("crowd/def-{i}.js"),
                "import { shared } from '../shared.js';\nexport function crowded() { shared(); }\n".into(),
            ));
        }
        let refs: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
        Project::indexed_once("cli-nav-graph-grouping", &refs)
    })
}

/// The fork's truncation project (`cli-truncation.test.ts`), its no-colour file (`color.ts`, `cli-no-color.test.ts`)
/// and a fifteen-function call chain in one file (`f<i>` on line i+1 calls `f<i-1>`) for impact depths.
fn small() -> &'static Project {
    static P: OnceLock<Project> = OnceLock::new();
    P.get_or_init(|| {
        let lib = [
            "export function target() {}",
            "export function helperA() {}",
            "export function helperB() {}",
            "export function helperC() {}",
            "export function source() { helperA(); helperB(); helperC(); }",
            "export function TargetHitOne() {}",
            "export function TargetHitTwo() {}",
            "export function TargetHitThree() {}",
        ]
        .join("\n");
        let mut files: Vec<(String, String)> = vec![("lib.ts".into(), lib)];
        for i in 0..3 {
            files.push((
                format!("caller-{i}.ts"),
                format!("import {{ target }} from './lib';\nexport function caller{i}() {{ target(); }}\n"),
            ));
        }
        files.push((
            "color.ts".into(),
            "export function alpha(): number { return beta(); }\nexport function beta(): number { return 1; }\n".into(),
        ));
        let chain: String = (0..15)
            .map(|i| if i == 0 { "function f0() {}\n".to_string() } else { format!("function f{i}() {{ f{}(); }}\n", i - 1) })
            .collect();
        files.push(("chain.ts".into(), chain));
        let refs: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
        Project::indexed_once("cli-nav-graph-small", &refs)
    })
}

fn unlinked_callers() -> &'static Project {
    static P: OnceLock<Project> = OnceLock::new();
    P.get_or_init(|| {
        let lib = "pub enum Strategy {
    Literal(LiteralStrategy),
    Prefix(PrefixStrategy),
    Suffix(SuffixStrategy),
}

use self::Strategy::*;

pub struct LiteralStrategy;
impl LiteralStrategy {
    pub fn is_match(&self, x: &str) -> bool { x.is_empty() }
}
pub struct PrefixStrategy;
impl PrefixStrategy {
    pub fn is_match(&self, x: &str) -> bool { x.len() > 1 }
}
pub struct SuffixStrategy;
impl SuffixStrategy {
    pub fn is_match(&self, x: &str) -> bool { x.len() > 2 }
}

pub fn matches(strategy: &Strategy, x: &str) -> bool {
    match *strategy {
        Literal(ref s) => s.is_match(x),
        Prefix(ref s) => s.is_match(x),
        Suffix(ref s) => s.is_match(x),
    }
}

pub fn lonely() {}
";
        Project::indexed_once("cli-nav-unlinked-callers", &[("src/lib.rs", lib)])
    })
}

fn call_sites() -> &'static Project {
    static P: OnceLock<Project> = OnceLock::new();
    P.get_or_init(|| {
        let mut source = String::from("export function target() {\n  target();\n}\nexport function multi() {\n  target();\n  target();\n  target();\n}\nexport function many() {\n");
        for _ in 0..12 {
            source.push_str("  target();\n");
        }
        source.push_str("}\n");
        Project::indexed_once("cli-nav-call-sites", &[("sites.ts", source.as_str())])
    })
}

// ---- running ----

/// `<command> -p <repo> <args...> -- <symbol>`, as the fork's tests run it.
fn run(p: &Project, command: &str, symbol: &str, args: &[&str]) -> Outcome {
    let repo = p.repo_text();
    let mut argv = vec![command, "-p", repo.as_str()];
    argv.extend_from_slice(args);
    argv.extend(["--", symbol]);
    p.run(&argv)
}

/// `run` with `--json`: exit 0, nothing on stderr, and the fork's part (`fork_json`).
/// Callees keeps its raw text for JavaScript number spellings; other commands return pretty JSON.
fn json_text(p: &Project, command: &str, symbol: &str, args: &[&str]) -> (Value, String) {
    let mut args = args.to_vec();
    args.push("--json");
    let r = run(p, command, symbol, &args);
    assert_eq!((r.code, r.err.as_str()), (0, ""), "{command} {symbol} {args:?}: {r:?}");
    let value: Value = serde_json::from_str(&r.out).unwrap_or_else(|e| panic!("{e}: {}", r.out));
    let fork = fork_json(command, value.clone());
    let raw = if command == "callees" {
        r.out
    } else {
        assert_eq!(r.out, pretty(&value), "{command} {symbol} {args:?}: pretty JSON");
        pretty(&fork)
    };
    (fork, raw)
}

fn json(p: &Project, command: &str, symbol: &str, args: &[&str]) -> Value {
    json_text(p, command, symbol, args).0
}

/// `run`: exit 0, nothing on stderr, and the text before the end block (`fork_text`).
fn text(p: &Project, command: &str, symbol: &str, args: &[&str]) -> String {
    let r = run(p, command, symbol, args);
    assert_eq!((r.code, r.err.as_str()), (0, ""), "{command} {symbol} {args:?}: {r:?}");
    fork_text(command, &r.out)
}

/// `run`, whose stdout must be the fork's text answer `fork` followed by the end block (`with_end`).
fn assert_text(p: &Project, command: &str, symbol: &str, args: &[&str], fork: &str) {
    let r = run(p, command, symbol, args);
    assert_eq!(r, answered(command, fork, &r), "{command} {symbol} {args:?}");
}

// ---- what SPEC-ting-server rules 45, 49 and 53 add to the fork's answers ----

/// The end block after the last blank line (rules 45 and 53): completeness for callers and
/// impact, none for callees, followed by stale lines and one or more uncolored index lines.
fn end_block<'a>(command: &str, out: &'a str) -> Result<(usize, &'a str), String> {
    let start = out.rfind("\n\n").ok_or("no blank line before the end block")? + 2;
    let block = &out[start..];
    let lines: Vec<&str> = block
        .strip_suffix('\n')
        .ok_or("the end block does not end with a newline")?
        .split('\n')
        .collect();
    let first = usize::from(command != "callees");
    if first == 1 && !(lines[0] == "Complete." || lines[0].starts_with("May be missing edges: ")) {
        return Err(format!("{:?} is not a completeness line", lines[0]));
    }
    let stale = lines[first..].iter().take_while(|line| line.starts_with("Stale: ")).count();
    let index = &lines[first + stale..];
    if index.is_empty() || !index.iter().all(|line| is_index_line(line)) {
        return Err(format!("{index:?} are not one or more Index lines"));
    }
    if block.contains('\x1b') {
        return Err("the end block is colored".into());
    }
    Ok((start, block))
}

/// `Index: <revision> write <count>`: a revision (`no revision` when none is recorded) and a decimal count.
fn is_index_line(line: &str) -> bool {
    line.strip_prefix("Index: ")
        .and_then(|rest| rest.rsplit_once(" write "))
        .is_some_and(|(revision, count)| !revision.is_empty() && !count.is_empty() && count.bytes().all(|b| b.is_ascii_digit()))
}

/// The text before the end block, ending in one newline. Compare whole answers through `with_end`.
fn fork_text(command: &str, out: &str) -> String {
    match end_block(command, out) {
        Ok((start, _)) => out[..start - 1].to_string(),
        Err(why) => panic!("{command}: {why}: {out:?}"),
    }
}

/// The fork's text, one blank line and the validated end block carried by `out`.
/// An invalid block gives a reason in place of the answer, so the comparison fails.
fn with_end(command: &str, fork: &str, out: &str) -> String {
    match end_block(command, out) {
        Ok((_, block)) => format!("{}\n\n{block}", fork.trim_end_matches('\n')),
        Err(why) => format!("<{command} answer without its end block: {why}>"),
    }
}

/// The run `got` should have been for the fork's text answer `fork`: status 0, `fork` with its end block
/// (`with_end`), nothing on stderr.
fn answered(command: &str, fork: &str, got: &Outcome) -> Outcome {
    Outcome { code: 0, out: with_end(command, fork, &got.out), err: String::new() }
}

fn fork_json(command: &str, mut value: Value) -> Value {
    let object = value.as_object_mut().unwrap_or_else(|| panic!("{command}: not an object"));
    if command == "callers" {
        let saved = take_last(object, "saved").expect("callers: saved must be last");
        let fields = saved.as_object().unwrap();
        assert_eq!(fields.keys().collect::<Vec<_>>(), [
            "files", "baseline_chars", "output_chars", "baseline_tokens", "output_tokens", "tokens_saved", "percent",
        ]);
        assert!(fields.values().all(Value::is_u64), "{saved}");
    }
    if let Some(stale) = take_last(object, "staleFiles") {
        assert!(!array(&stale).is_empty() && array(&stale).iter().all(Value::is_string), "{command}: staleFiles {stale}");
    }
    let state = take_last(object, "indexState").unwrap_or_else(|| panic!("{command}: indexState is not last"));
    assert!(!array(&state).is_empty(), "{command}: indexState {state}");
    for layer in array(&state) {
        let keys: Vec<&str> = layer.as_object().map(|o| o.keys().map(String::as_str).collect()).unwrap_or_default();
        assert_eq!(keys, ["folder", "revision", "writes"], "{command}: {layer}");
        assert!(layer["folder"].is_string() && (layer["revision"].is_string() || layer["revision"].is_null()), "{layer}");
        assert!(layer["writes"].is_u64(), "{command}: {layer}");
    }
    if command != "callees" {
        let completeness = take_last(object, "completeness")
            .unwrap_or_else(|| panic!("{command}: completeness is not last"));
        let keys: Vec<&str> = completeness.as_object()
            .map(|o| o.keys().map(String::as_str).collect())
            .unwrap_or_default();
        assert_eq!(keys, ["complete", "reasons"], "{command}: {completeness}");
        let reasons = array(&completeness["reasons"]);
        assert_eq!(
            completeness["complete"], json!(reasons.is_empty()), "{command}: {completeness}"
        );
        assert!(reasons.iter().all(|r| r["kind"].is_string() && r["detail"].is_string()));
    } else {
        assert!(!object.contains_key("completeness"), "{command}: {object:?}");
    }
    if command == "impact" {
        for definition in object.get_mut("definitions").and_then(Value::as_array_mut).into_iter().flatten() {
            strip_uncertain_paths(definition.get_mut("affected"));
        }
        strip_uncertain_paths(object.get_mut("affected"));
    }
    value
}

/// Checks that every entry of an impact `affected` list ends with a bool `uncertainPath` (rule 49), and removes it.
fn strip_uncertain_paths(affected: Option<&mut Value>) {
    for entry in affected.and_then(Value::as_array_mut).into_iter().flatten() {
        let mark = entry.as_object_mut().and_then(|o| take_last(o, "uncertainPath"));
        assert!(mark.as_ref().is_some_and(Value::is_boolean), "impact: uncertainPath is not last: {entry}");
    }
}

/// `key`'s value removed from `object` when it is the last key; `None` when `object` lacks it. A `key` that is there
/// but not last fails the test.
fn take_last(object: &mut serde_json::Map<String, Value>, key: &str) -> Option<Value> {
    if object.keys().next_back().map(String::as_str) == Some(key) {
        return object.remove(key);
    }
    assert!(!object.contains_key(key), "{key} is not the last key");
    None
}

fn result_key(command: &str) -> &str {
    if command == "impact" { "affected" } else { command }
}

fn array(v: &Value) -> &Vec<Value> {
    v.as_array().unwrap_or_else(|| panic!("not an array: {v}"))
}

fn names(v: &Value) -> Vec<&str> {
    array(v).iter().map(|n| n["name"].as_str().unwrap()).collect()
}

// ---- owners ----

fn owner<T>(p: &Project, f: impl FnOnce(&IndexedProject) -> T) -> T {
    let project = IndexedProject::open(&p.repo()).unwrap();
    let answer = f(&project);
    project.close().unwrap();
    answer
}

/// The one definition named `name` in `path`.
fn def(p: &Project, name: &str, path: &str) -> Node {
    owner(p, |project| SymbolLookupHost::nodes_by_name(project, name))
        .into_iter()
        .find(|n| n.file_path == path)
        .unwrap_or_else(|| panic!("no {name} in {path}"))
}

/// The owner's call-site rows and their edges, or impact nodes and edges at `depth`, from `node`.
fn reached(p: &Project, command: &str, node: &Node, depth: u32) -> (Vec<Node>, Vec<Edge>) {
    owner(p, |project| {
        let walk = GraphTraverser::new(project.graph());
        match command {
            "impact" => {
                let sub = walk.get_impact_radius(&node.id, depth);
                (sub.nodes().to_vec(), sub.edges.clone())
            }
            _ => {
                let direction = if command == "callers" { CallSiteDirection::Callers } else { CallSiteDirection::Callees };
                let rows = walk.get_call_sites(&node.id, direction);
                (rows.iter().map(|row| row.node.clone()).collect(), rows.into_iter().flat_map(|row| row.edges).collect())
            }
        }
    })
}

/// The fork's `cliNode`.
fn cli_node(n: &Node) -> Value {
    json!({"name": n.name, "kind": n.kind, "filePath": n.file_path, "startLine": n.start_line})
}

/// `{ id, ...cliNode }`.
fn with_id(n: &Node) -> Value {
    json!({"id": n.id, "name": n.name, "kind": n.kind, "filePath": n.file_path, "startLine": n.start_line})
}

/// The fork's `cliDefinition([n]).definition`.
fn definition(n: &Node) -> Value {
    json!({"name": n.name, "kind": n.kind, "filePath": n.file_path, "startLine": n.start_line, "id": n.id,
        "qualifiedName": n.qualified_name, "language": n.language})
}

/// The distinct kinds of `edges` whose near end (source for callers, target for callees) is `id`.
fn relationships(command: &str, edges: &[Edge], id: &str) -> Value {
    let mut kinds: Vec<Value> = Vec::new();
    for e in edges.iter().filter(|e| if command == "callers" { e.source == id } else { e.target == id }) {
        let kind = serde_json::to_value(&e.kind).unwrap();
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    Value::Array(kinds)
}

fn pretty(v: &Value) -> String {
    format!("{}\n", serde_json::to_string_pretty(v).unwrap())
}

// ---- definition grouping (cli-definition-grouping.test.ts) ----

#[test]
fn validation_json_attributes_every_result_and_edge_to_its_own_definition() {
    let _slot = process_slot(false);
    let p = grouping();
    for command in COMMANDS {
        let out = json(p, command, "handle", &[]);
        assert_eq!((&out["ambiguous"], &out["aggregation"]), (&json!(true), &json!("union")), "{command}");
        assert_eq!(array(&out["definitions"]).len(), 2, "{command}");
        let key = result_key(command);
        for (dir, other) in [("a", "b"), ("b", "a")] {
            let group = array(&out["definitions"])
                .iter()
                .find(|d| d["definition"]["filePath"] == format!("{dir}/svc.js"))
                .unwrap_or_else(|| panic!("{command}: no {dir}/svc.js definition"));
            assert_eq!(group["definition"]["name"], "handle");
            assert_eq!(group["definition"]["kind"], "function");
            assert_eq!(group["definition"]["startLine"], 2);
            assert_eq!(array(&group["roots"]).len(), 1);
            assert!(!array(&group[key]).is_empty(), "{command} {dir}");
            assert!(array(&group[key]).iter().all(|n| n["filePath"].as_str().unwrap().starts_with(&format!("{dir}/"))));
            assert!(!group.to_string().contains(&format!("\"filePath\":\"{other}/")), "{command} {dir}");
            let (nodes, _) = reached(p, command, &def(p, "handle", &format!("{dir}/svc.js")), 2);
            let got: HashSet<&str> = array(&group[key]).iter().map(|n| n["id"].as_str().unwrap()).collect();
            let want: HashSet<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
            assert_eq!(got, want, "{command} {dir}");
            let mut ids = got.clone();
            ids.extend(array(&group["roots"]).iter().map(|r| r.as_str().unwrap()));
            assert!(!array(&group["edges"]).is_empty(), "{command} {dir}");
            for edge in array(&group["edges"]) {
                assert!(ids.contains(edge["source"].as_str().unwrap()), "{command} {edge}");
                assert!(ids.contains(edge["target"].as_str().unwrap()), "{command} {edge}");
            }
        }
    }
}

#[test]
fn validation_text_prints_each_definition_above_only_its_own_results() {
    let _slot = process_slot(false);
    let p = grouping();
    for command in COMMANDS {
        let out = text(p, command, "handle", &[]);
        assert!(out.contains("2 distinct definitions") && out.contains("--file"), "{command}: {out}");
        let sections: Vec<&str> = out.split("function handle (javascript) — ").skip(1).collect();
        assert_eq!(sections.len(), 2, "{command}: {out}");
        for section in sections {
            let dir = if section.starts_with("a/svc.js:2") { "a" } else { "b" };
            assert!(section.starts_with(&format!("{dir}/svc.js:2")), "{command}: {section}");
            let expected = if command == "callees" {
                format!("{dir}/{}.js", if dir == "a" { "alpha" } else { "beta" })
            } else {
                format!("{dir}/main.js")
            };
            assert!(section.contains(&expected), "{command}: {section}");
            assert!(!section.contains(if dir == "a" { "b/" } else { "a/" }), "{command}: {section}");
        }
    }
}

#[test]
fn validation_file_narrows_to_one_definition_with_or_without_a_leading_dot_slash() {
    let _slot = process_slot(false);
    let p = grouping();
    for command in COMMANDS {
        for file in ["a/svc.js", "./a/svc.js"] {
            let out = json(p, command, "handle", &["--file", file]);
            assert_eq!(array(&out["definitions"]).len(), 1, "{command} {file}");
            assert_eq!(out["definitions"][0]["definition"]["filePath"], "a/svc.js");
            assert!(array(&out["targets"]).iter().all(|n| n["filePath"] == "a/svc.js"));
            assert_eq!((&out["ambiguous"], &out["filteredOut"]), (&json!(false), &json!(false)));
            assert_eq!(out["file"], file, "{command}: `file` is the option as given");
            assert!(out.get("note").is_none(), "{command}: no note when the filter matched");
            assert!(array(&out[result_key(command)]).iter().all(|n| n["filePath"].as_str().unwrap().starts_with("a/")));
            let human = text(p, command, "handle", &["-f", file]);
            assert!(!human.contains("b/") && !human.contains("distinct definitions"), "{command}: {human}");
            assert!(human.contains(if command == "callees" { "a/alpha.js" } else { "a/main.js" }), "{command}: {human}");
        }
        let both = json(p, command, "handle", &["-f", "svc.js"]);
        assert_eq!(array(&both["definitions"]).len(), 2, "{command}: a suffix of both files keeps both");
        assert_eq!(both["filteredOut"], false);
    }
}

#[test]
fn validation_a_file_matching_no_definition_shows_all_with_the_note_in_json_and_as_a_warning() {
    let _slot = process_slot(false);
    let p = grouping();
    let note = "no definition of \"handle\" matches file \"missing.js\" — showing all definitions instead.";
    for command in COMMANDS {
        let (out, raw) = json_text(p, command, "handle", &["--file", "missing.js"]);
        assert_eq!((&out["filteredOut"], &out["note"]), (&json!(true), &json!(note)), "{command}");
        assert_eq!(array(&out["definitions"]).len(), 2);
        let order: Vec<usize> = ["\"aggregation\"", "\"file\"", "\"filteredOut\"", "\"note\"", "\"definitions\""]
            .iter()
            .map(|k| raw.find(k).unwrap_or_else(|| panic!("{command}: no {k}")))
            .collect();
        assert!(order.windows(2).all(|w| w[0] < w[1]), "{command}: key order {raw}");
        let human = text(p, command, "handle", &["--file", "missing.js"]);
        assert!(human.starts_with(&format!("{} {note}\n", G.warn)), "{command}: the warning leads stdout: {human}");
    }
}

#[test]
fn validation_without_a_file_the_json_omits_file_and_note() {
    let _slot = process_slot(false);
    let p = grouping();
    for command in COMMANDS {
        let (out, _) = json_text(p, command, "handle", &[]);
        assert!(out.get("file").is_none() && out.get("note").is_none(), "{command}: {out}");
        assert_eq!(out["filteredOut"], false);
    }
}

#[test]
fn validation_same_file_overloads_stay_one_definition() {
    let _slot = process_slot(false);
    let p = grouping();
    assert!(owner(p, |project| SymbolLookupHost::nodes_by_name(project, "convert")).len() > 1);
    for command in COMMANDS {
        let out = json(p, command, "convert", &[]);
        assert_eq!(array(&out["definitions"]).len(), 1, "{command}");
        assert!(array(&out["definitions"][0]["roots"]).len() > 1, "{command}");
        assert_eq!(out["ambiguous"], false);
        assert!(!array(&out["definitions"][0][result_key(command)]).is_empty(), "{command}");
    }
}

#[test]
fn validation_an_unknown_qualified_name_is_not_found_and_never_another_definition() {
    let _slot = process_slot(false);
    let p = grouping();
    for command in COMMANDS {
        let out = text(p, command, "Missing.run", &[]);
        assert!(out.starts_with(&format!("{} Symbol \"Missing.run\" not found", G.info)), "{command}: {out}");
        assert!(!out.contains("leftOnly") && !out.contains("rightOnly"), "{command}: {out}");
    }
}

#[test]
fn validation_different_qualified_names_in_one_file_are_separate_definitions() {
    let _slot = process_slot(false);
    let p = grouping();
    let out = json(p, "callees", "run", &["--file", "scopes.ts"]);
    assert_eq!(array(&out["definitions"]).len(), 2);
    for name in ["Left", "Right"] {
        let group = array(&out["definitions"])
            .iter()
            .find(|d| d["definition"]["qualifiedName"] == format!("{name}::run"))
            .unwrap_or_else(|| panic!("no {name}::run: {out}"));
        assert_eq!(names(&group["callees"]), vec![format!("{}Only", name.to_lowercase())]);
    }
    let qualified = json(p, "callees", "Left.run", &[]);
    assert_eq!(array(&qualified["definitions"]).len(), 1);
    assert_eq!(names(&qualified["callees"]), vec!["leftOnly"]);
}

#[test]
#[ignore = "waits for tools-callees-reference-kinds (held for Bob)"]
fn validation_a_definition_with_no_edges_is_listed_empty() {
    let _slot = process_slot(false);
    let p = grouping();
    for command in ["callers", "callees"] {
        let out = json(p, command, "quiet", &[]);
        assert_eq!(array(&out["definitions"]).len(), 2, "{command}");
        let empty = array(&out["definitions"]).iter().find(|d| d["definition"]["filePath"] == "quiet-a.js").unwrap();
        assert_eq!((&empty[command], &empty["edges"]), (&json!([]), &json!([])), "{command}");
        assert_eq!((&empty["total"], &empty["limit"], &empty["truncated"]), (&json!(0), &json!(20), &json!(false)));
        assert!(text(p, command, "quiet", &[]).contains(&format!("  (no {command})\n")), "{command}");
    }
}

#[test]
fn validation_callers_json_unions_call_sites_and_recursion_across_definitions() {
    let _slot = process_slot(false);
    // slow: indexing the shared grouping fixture through the binary took 36 seconds in isolation.
    let out = json(grouping(), "callers", "siteTarget", &[]);
    let definitions = array(&out["definitions"]);
    assert_eq!(definitions.len(), 2);
    let a = definitions.iter().find(|d| d["definition"]["filePath"] == "a/site-target.js").unwrap();
    let b = definitions.iter().find(|d| d["definition"]["filePath"] == "b/site-target.js").unwrap();

    for (rows, expected) in [
        (&a["callers"], vec![
            ("siteCaller", "site-caller.js", json!([4, 6]), "calls", false),
            ("siteTarget", "a/site-target.js", json!([3]), "calls", true),
            ("site-caller.js", "site-caller.js", json!([1]), "imports", false),
        ]),
        (&b["callers"], vec![
            ("siteCaller", "site-caller.js", json!([5]), "calls", false),
            ("siteTarget", "a/site-target.js", json!([4]), "calls", false),
            ("site-caller.js", "site-caller.js", json!([2]), "imports", false),
            ("site-target.js", "a/site-target.js", json!([1]), "imports", false),
        ]),
        (&out["callers"], vec![
            ("siteCaller", "site-caller.js", json!([4, 5, 6]), "calls", false),
            ("siteTarget", "a/site-target.js", json!([3, 4]), "calls", true),
            ("site-caller.js", "site-caller.js", json!([1, 2]), "imports", false),
            ("site-target.js", "a/site-target.js", json!([1]), "imports", false),
        ]),
    ] {
        assert_eq!(array(rows).len(), expected.len(), "{rows}");
        for (name, path, lines, relationship, recursive) in expected {
            let row = array(rows).iter().find(|row| row["name"] == name && row["filePath"] == path)
                .unwrap_or_else(|| panic!("missing {name} in {path}: {rows}"));
            assert_eq!(row["lines"], lines, "{row}");
            assert_eq!(row["relationships"], json!([relationship]), "{row}");
            assert_eq!(row["recursive"], json!(recursive), "{row}");
            assert!(row.get("edges").is_none(), "{row}");
        }
    }
}

#[test]
fn validation_a_shared_neighbour_is_in_each_definition_and_once_in_the_union() {
    let _slot = process_slot(false);
    let p = grouping();
    for (command, shared) in [("callers", "both"), ("callees", "shared")] {
        let out = json(p, command, "work", &[]);
        assert_eq!(array(&out["definitions"]).len(), 2, "{command}");
        for group in array(&out["definitions"]) {
            assert!(names(&group[command]).contains(&shared), "{command}: {group}");
        }
        assert_eq!(names(&out[command]).iter().filter(|n| **n == shared).count(), 1, "{command}");
    }
}

#[test]
fn validation_the_limit_applies_to_each_definition_and_the_union_independently() {
    let _slot = process_slot(false);
    let p = grouping();
    for (command, total, per_definition) in [("callers", 6, 4), ("callees", 3, 2)] {
        let out = json(p, command, "work", &["--limit", "1"]);
        assert_eq!((&out["total"], &out["limit"], &out["truncated"]), (&json!(total), &json!(1), &json!(true)), "{command}");
        assert_eq!(array(&out[command]).len(), 1);
        for group in array(&out["definitions"]) {
            assert_eq!((&group["total"], &group["limit"], &group["truncated"]), (&json!(per_definition), &json!(1), &json!(true)));
            assert_eq!(array(&group[command]).len(), 1);
            assert!(!array(&group["edges"]).is_empty());
            let near = if command == "callers" { "source" } else { "target" };
            assert!(array(&group["edges"]).iter().all(|edge| edge[near] == group[command][0]["id"]), "{command}");
        }
        let human = text(p, command, "work", &["--limit", "1"]);
        let expected = if command == "callers" {
            format!("Showing 1 of {per_definition} callers; pass --limit {per_definition} to show all.\n")
        } else {
            format!("Showing 1 of {per_definition}; pass --limit to widen.\n")
        };
        assert_eq!(human.matches(&expected).count(), 2, "{command}: {human}");
        let complete = json(p, command, "work", &["--limit", "100"]);
        assert_eq!((&complete["total"], &complete["limit"], &complete["truncated"]), (&json!(total), &json!(100), &json!(false)));
        for group in array(&complete["definitions"]) {
            assert_eq!((&group["total"], &group["truncated"]), (&json!(per_definition), &json!(false)));
            assert_eq!(array(&group[command]).len(), per_definition);
        }
    }
}

#[test]
fn validation_impact_depth_applies_within_each_definition_with_its_own_counts() {
    let _slot = process_slot(false);
    let p = grouping();
    for depth in [1u64, 2] {
        let out = json(p, "impact", "handle", &["--depth", &depth.to_string()]);
        assert_eq!(out["depth"], depth);
        // Each root also has an importing file node at depth one.
        assert_eq!((&out["nodeCount"], &out["edgeCount"]), (&json!(2 * (depth + 2)), &json!(2 * (depth + 1))), "{depth}");
        for group in array(&out["definitions"]) {
            assert_eq!(group["nodeCount"], depth + 2);
            assert_eq!(array(&group["affected"]).len() as u64, depth + 2);
            assert_eq!(group["edgeCount"], depth + 1);
            assert_eq!(array(&group["edges"]).len() as u64, depth + 1);
        }
    }
}

#[test]
fn validation_definitions_beyond_the_search_cap_are_all_listed_and_each_can_be_narrowed_to() {
    let _slot = process_slot(false);
    let p = grouping();
    let out = json(p, "callees", "crowded", &[]);
    assert_eq!(array(&out["definitions"]).len(), 55);
    for group in array(&out["definitions"]) {
        assert_eq!(names(&group["callees"]), vec!["shared"]);
    }
    let narrowed = json(p, "callees", "crowded", &["--file", "crowd/def-54.js"]);
    assert_eq!(array(&narrowed["definitions"]).len(), 1);
    assert_eq!(narrowed["definitions"][0]["definition"]["filePath"], "crowd/def-54.js");
}

#[test]
fn validation_callers_text_reports_unlinked_references() {
    let _slot = process_slot(false);
    let p = unlinked_callers();
    let qualified_expected = "\nCallers of \"LiteralStrategy::is_match\" (0):\n\n\
         method LiteralStrategy::is_match (rust) — src/lib.rs:11\nℹ No callers found in the index for \"LiteralStrategy::is_match\"\n\
         \n> 3 references named \"is_match\" were not linked to any definition; callers may be among them:\n\
         > - src/lib.rs:24\n> - src/lib.rs:25\n> - src/lib.rs:26\n";
    let cases = [
        (None, "callers", "is_match", "\nCallers of \"is_match\" — 3 distinct definitions (narrow with --file):\n\
         \nmethod LiteralStrategy::is_match (rust) — src/lib.rs:11 (0):\n\n  (no callers found in the index)\n\
         \nmethod PrefixStrategy::is_match (rust) — src/lib.rs:15 (0):\n\n  (no callers found in the index)\n\
         \nmethod SuffixStrategy::is_match (rust) — src/lib.rs:19 (0):\n\n  (no callers found in the index)\n\
         \n> 3 references named \"is_match\" were not linked to any definition; callers may be among them:\n\
         > - src/lib.rs:24\n> - src/lib.rs:25\n> - src/lib.rs:26\n"),
        (None, "callers", "LiteralStrategy::is_match", qualified_expected),
        (Some("UPDATE unresolved_refs SET reference_name='is_match', name_tail='' WHERE status='failed' AND line=24"), "callers", "LiteralStrategy::is_match", qualified_expected),
        (None, "callers", "lonely", "\nCallers of \"lonely\" (0):\n\nfunction lonely (rust) — src/lib.rs:30\nℹ No callers found in the index for \"lonely\"\n"),
        (None, "callees", "is_match", "\nCallees of \"is_match\" — 3 distinct definitions (narrow with --file):\n\
         \nmethod LiteralStrategy::is_match (rust) — src/lib.rs:11 (0):\n\n  (no callees found in the index)\n\
         \nmethod PrefixStrategy::is_match (rust) — src/lib.rs:15 (0):\n\n  (no callees found in the index)\n\
         \nmethod SuffixStrategy::is_match (rust) — src/lib.rs:19 (0):\n\n  (no callees found in the index)\n"),
    ];
    let mut failures = Vec::new();
    for (update, command, symbol, expected) in cases {
        let isolated = update.map(|sql| {
            let source = std::fs::read_to_string(p.repo().join("src/lib.rs")).unwrap();
            let project = Project::indexed_once("cli-nav-unlinked-callers-exact-name-only", &[("src/lib.rs", &source)]);
            let conn = rusqlite::Connection::open(database_path(&project.repo())).unwrap();
            assert_eq!(conn.execute(sql, []).unwrap(), 1, "exact-name-only");
            project
        });
        let label = if update.is_some() { "exact-name-only" } else { "shared" };
        let got = run(isolated.as_ref().unwrap_or(p), command, symbol, &[]);
        if command == "callers" && symbol != "lonely" {
            assert_eq!(
                end_block(command, &got.out).unwrap().1.lines().next().unwrap(),
                "May be missing edges: 3 unresolved references named is_match",
                "{label} {symbol}"
            );
        }
        if got == answered(command, expected, &got) {
            eprintln!("PASS {label} {command} {symbol}");
        } else {
            let want = answered(command, expected, &got).out;
            failures.push(format!("FAIL {label} {command} {symbol}: expected stdout {want:?}; got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn validation_an_ambiguous_text_answer_with_a_negative_limit_shows_the_forks_counts() {
    let _slot = process_slot(false);
    let p = grouping();
    let expected = format!(
        "\nCallers of \"quiet\" — 2 distinct definitions (narrow with --file):\n\
         \nfunction quiet (javascript) — quiet-a.js:1 (0 of 0):\n\n  (no callers found in the index)\nShowing 0 of 0 callers; pass --limit 0 to show all.\n\
         \nfunction quiet (javascript) — quiet-b.js:2 (0 of 1):\n\nShowing 0 of 1 callers; pass --limit 1 to show all.\n"
    );
    assert_text(p, "callers", "quiet", &["-l", "-1"], &expected);
}

// ---- truncation (cli-truncation.test.ts) ----

#[test]
fn validation_callers_truncation_is_reported_in_json_and_text() {
    let _slot = process_slot(false);
    let p = small();
    let complete = json(p, "callers", "target", &["--limit", "100"]);
    let total = array(&complete["callers"]).len();
    assert!(total > 2, "{complete}");
    assert_eq!((&complete["total"], &complete["limit"], &complete["truncated"]), (&json!(total), &json!(100), &json!(false)));
    let out = json(p, "callers", "target", &["--limit", "2"]);
    assert_eq!(array(&out["callers"]).len(), 2);
    assert_eq!((&out["total"], &out["limit"], &out["truncated"]), (&json!(total), &json!(2), &json!(true)));
    let human = text(p, "callers", "target", &["--limit", "2"]);
    assert!(human.starts_with(&format!("\nCallers of \"target\" (2 of {total}):\n\n")), "{human}");
    assert!(human.ends_with(&format!("Showing 2 of {total} callers; pass --limit {total} to show all.\n")), "{human}");
}

const SOURCE_HEAD: &str = "function source (typescript) — lib.ts:5\n";
/// The callees of `source` in the fork's order, worked out here rather than taken from a traversal: the fork reads
/// outgoing edges `ORDER BY kind, target, line, col` (`queries.ts:2652`), all three edges are `calls`, so they come
/// in order of the target's node id as SQLite sorts TEXT (bytewise, as Rust's `str` ordering is). The ids are the
/// index's own rows (`Store::nodes_by_name`).
fn source_callees() -> Vec<Node> {
    let store = Store::open_reader(&database_path(&small().repo())).unwrap();
    let mut nodes: Vec<Node> = ["helperA", "helperB", "helperC"]
        .iter()
        .map(|name| {
            let rows = store.nodes_by_name(name).unwrap();
            assert_eq!(rows.len(), 1, "{name}: {rows:?}");
            rows.into_iter().next().unwrap()
        })
        .collect();
    store.close().unwrap();
    nodes.sort_by(|a, b| a.id.as_bytes().cmp(b.id.as_bytes()));
    nodes
}

/// The names of the first `n` callees of `source`.
fn callee_names(n: usize) -> Vec<String> {
    source_callees().into_iter().take(n).map(|c| c.name).collect()
}

/// The text rows of the first `n` callees of `source`.
fn callee_rows(n: usize) -> String {
    source_callees()
        .iter()
        .take(n)
        .map(|c| format!("function    {}\n  lib.ts:{}\n\n", c.name, c.start_line))
        .collect()
}

#[test]
fn validation_callees_truncation_is_reported_in_json_and_text() {
    let _slot = process_slot(false);
    let p = small();
    let out = json(p, "callees", "source", &["--limit", "2"]);
    assert_eq!(names(&out["callees"]), callee_names(2));
    assert_eq!((&out["total"], &out["limit"], &out["truncated"]), (&json!(3), &json!(2), &json!(true)));
    assert_eq!(
        text(p, "callees", "source", &["--limit", "2"]),
        format!("\nCallees of \"source\" (2 of 3):\n\n{SOURCE_HEAD}{}Showing 2 of 3; pass --limit to widen.\n", callee_rows(2))
    );
    let complete = json(p, "callees", "source", &["--limit", "100"]);
    assert_eq!((&complete["total"], &complete["limit"], &complete["truncated"]), (&json!(3), &json!(100), &json!(false)));
    let ids: Vec<&str> = array(&complete["definitions"][0]["callees"]).iter().map(|n| n["id"].as_str().unwrap()).collect();
    assert_eq!(ids, source_callees().iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), "by target id, bytewise");
    assert_text(
        p, "callees", "source", &[],
        &format!("\nCallees of \"source\" (3):\n\n{SOURCE_HEAD}{}", callee_rows(3)),
    );
}

#[test]
fn validation_callers_text_lists_each_site_caps_and_marks_recursion() {
    let _slot = process_slot(false);
    let p = call_sites();
    let mut rows = vec![
        (def(p, "target", "sites.ts").id, "function    target (calls itself)\n  sites.ts:2\n\n"),
        (def(p, "multi", "sites.ts").id, "function    multi\n  sites.ts:5, 6, 7\n\n"),
        (def(p, "many", "sites.ts").id, "function    many\n  sites.ts:10, 11, 12, 13, 14, 15, 16, 17, 18, 19, +2 more\n\n"),
    ];
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    let expected = format!("\nCallers of \"target\" (3):\n\nfunction target (typescript) — sites.ts:1\n{}", rows.iter().map(|row| row.1).collect::<String>());
    assert_text(p, "callers", "target", &[], &expected);
}

#[test]
fn validation_callees_text_uses_declaration_line_not_call_sites() {
    let _slot = process_slot(false);
    assert_text(
        call_sites(), "callees", "many", &[],
        "\nCallees of \"many\" (1):\n\nfunction many (typescript) — sites.ts:9\n\
         function    target\n  sites.ts:1\n\n",
    );
}

#[test]
fn validation_call_site_json_lists_uncapped_lines_recursion_and_definition_edges() {
    let _slot = process_slot(false);
    let p = call_sites();
    let out = json(p, "callers", "target", &[]);
    for list in [&out["definitions"][0]["callers"], &out["callers"]] {
        for (name, lines, recursive) in [("multi", json!([5, 6, 7]), false), ("many", json!((10..=21).collect::<Vec<_>>()), false), ("target", json!([2]), true)] {
            let row = array(list).iter().find(|row| row["name"] == name).unwrap();
            assert_eq!((&row["lines"], &row["recursive"]), (&lines, &json!(recursive)), "{name}");
            assert!(row.get("edges").is_none());
        }
    }
    let edges = array(&out["definitions"][0]["edges"]);
    assert_eq!(edges.len(), 16);
    let mut lines: Vec<u64> = edges.iter().map(|edge| edge["line"].as_u64().unwrap()).collect();
    lines.sort_unstable();
    assert_eq!(lines, [vec![2, 5, 6, 7], (10..=21).collect()].concat());
    let callees = json(p, "callees", "many", &[]);
    assert_eq!(callees["callees"][0]["lines"], json!((10..=21).collect::<Vec<_>>()));
    assert_eq!(callees["callees"][0]["recursive"], false);
    assert!(callees["callees"][0].get("edges").is_none());
}

// ---- exact answers ----

/// The fork always prints provenance, including null when the edge has none.
fn fork_edges(edges: &[Edge]) -> Vec<Value> {
    edges.iter().map(|edge| {
        let mut value = serde_json::to_value(edge).unwrap();
        if edge.provenance.is_none() {
            value.as_object_mut().unwrap().insert("provenance".into(), Value::Null);
        }
        value
    }).collect()
}

#[test]
fn validation_callers_json_is_the_forks_object_key_for_key() {
    let _slot = process_slot(false);
    let p = small();
    let (beta, alpha) = (def(p, "beta", "color.ts"), def(p, "alpha", "color.ts"));
    let (nodes, edges) = reached(p, "callers", &beta, 1);
    assert_eq!(nodes, vec![alpha.clone()]);
    let rel = relationships("callers", &edges, &alpha.id);
    let mut listed = with_id(&alpha);
    listed["relationships"] = rel.clone();
    listed["lines"] = json!([1]);
    listed["recursive"] = json!(false);
    let mut union = cli_node(&alpha);
    union["relationships"] = rel;
    union["lines"] = json!([1]);
    union["recursive"] = json!(false);
    let expected = json!({
        "symbol": "beta",
        "targets": [definition(&beta)],
        "ambiguous": false,
        "aggregation": "definition",
        "filteredOut": false,
        "definitions": [{
            "definition": definition(&beta),
            "roots": [beta.id],
            "callers": [listed],
            "edges": fork_edges(&edges),
            "total": 1,
            "limit": 20,
            "truncated": false,
        }],
        "callers": [union],
        "total": 1,
        "limit": 20,
        "truncated": false,
    });
    assert_eq!(json_text(p, "callers", "beta", &[]).1, pretty(&expected));
}

#[test]
fn validation_color_callers_flags_and_environment_follow_the_fork() {
    let _slot = process_slot(false);
    let p = small();
    let plain = "\nCallers of \"beta\" (1):\n\nfunction beta (typescript) — color.ts:2\nfunction    alpha\n  color.ts:1\n\n";
    let got = run(p, "callers", "beta", &[]);
    assert_eq!(got, answered("callers", plain, &got));
    // The fork's lines are colored; the end block after them never is (`end_block` refuses an escape there).
    let colored = "\x1b[1m\nCallers of \"beta\" (1):\n\x1b[0m\n\x1b[2mfunction beta (typescript) — color.ts:2\x1b[0m\n\x1b[36mfunction    \x1b[0m\x1b[37malpha\x1b[0m\x1b[2m\x1b[0m\n\x1b[2m  color.ts:1\x1b[0m\n\n";
    let repo = p.repo_text();
    for args in [vec!["--color", "callers", "beta", "-p", repo.as_str()], vec!["callers", "--color", "beta", "-p", repo.as_str()]] {
        let got = p.run(&args);
        assert_eq!(got, answered("callers", colored, &got), "{args:?}");
    }
    let args = ["callers", "beta", "-p", repo.as_str()];
    let got = p.run_in(&p.repo(), &[("FORCE_COLOR", "1")], &args);
    assert_eq!(got, answered("callers", colored, &got));
    let got = p.run_in(&p.repo(), &[("NO_COLOR", "1")], &["--color", "callers", "beta", "-p", repo.as_str()]);
    assert_eq!(got, answered("callers", colored, &got));
    for argv in [vec!["--no-color", "callers", "beta", "-p", repo.as_str()], vec!["callers", "beta", "-p", repo.as_str(), "--no-color"], vec!["--color", "--no-color", "callers", "beta", "-p", repo.as_str()], vec!["--no-color", "--color", "callers", "beta", "-p", repo.as_str()]] {
        let got = p.run_in(&p.repo(), &[("FORCE_COLOR", "1")], &argv);
        assert_eq!(got, answered("callers", plain, &got), "{argv:?}");
    }
    let got = p.run_in(&p.repo(), &[("NO_COLOR", "1")], &args);
    assert_eq!(got, answered("callers", plain, &got));
    let json = p.run(&["callers", "beta", "-p", repo.as_str(), "-j"]);
    assert_eq!(p.run(&["--color", "callers", "beta", "-p", repo.as_str(), "-j"]), json);
    assert!(!json.out.contains('\x1b') && !json.err.contains('\x1b'));
}

#[test]
fn validation_impact_json_and_text_are_the_forks() {
    let _slot = process_slot(false);
    let p = small();
    let f13 = def(p, "f13", "chain.ts");
    let (nodes, edges) = reached(p, "impact", &f13, 1);
    assert_eq!(nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), vec!["f13", "f14"]);
    let expected = json!({
        "symbol": "f13",
        "depth": 1,
        "targets": [definition(&f13)],
        "ambiguous": false,
        "aggregation": "definition",
        "filteredOut": false,
        "definitions": [{
            "definition": definition(&f13),
            "roots": [f13.id],
            "nodeCount": nodes.len(),
            "edgeCount": edges.len(),
            "affected": nodes.iter().map(with_id).collect::<Vec<_>>(),
            "edges": fork_edges(&edges),
        }],
        "nodeCount": nodes.len(),
        "edgeCount": edges.len(),
        "affected": nodes.iter().map(cli_node).collect::<Vec<_>>(),
    });
    assert_eq!(json_text(p, "impact", "f13", &["-d", "1"]).1, pretty(&expected));
    assert_text(
        p,
        "impact",
        "f13",
        &["-d", "1"],
        "\nImpact of changing \"f13\" — 2 affected symbols:\n\nfunction f13 (typescript) — chain.ts:14\nchain.ts\n  function    f13:14\n  function    f14:15\n\n",
    );
}

// ---- Every numeric value gives the fork's answer ----

/// `callees source` (three callees) with `limit_args`: the JSON's top-level callee names, `limit` and `truncated`
/// (the one definition says the same), its raw text, and the text answer.
fn callees_with(limit_args: &[&str]) -> (Vec<String>, Value, Value, String, String) {
    let p = small();
    let (out, raw) = json_text(p, "callees", "source", limit_args);
    let group = &out["definitions"][0];
    assert_eq!(names(&group["callees"]), names(&out["callees"]), "{limit_args:?}");
    assert_eq!((&group["limit"], &group["truncated"]), (&out["limit"], &out["truncated"]), "{limit_args:?}");
    assert_eq!((&out["total"], &group["total"]), (&json!(3), &json!(3)), "{limit_args:?}");
    let listed = names(&out["callees"]).into_iter().map(String::from).collect();
    (listed, out["limit"].clone(), out["truncated"].clone(), raw, text(p, "callees", "source", limit_args))
}

#[test]
fn validation_a_zero_or_negative_limit_slices_as_javascript_does() {
    let _slot = process_slot(false);
    let head = "\nCallees of \"source\"";
    for (args, kept, limit) in [
        (vec!["-l", "0"], 0, json!(0)),
        (vec!["-l", "-0"], 0, json!(0)),
        (vec!["-l", "-1"], 2, json!(-1)),
        (vec!["--limit", "-5"], 0, json!(-5)),
    ] {
        let (got, got_limit, truncated, _, human) = callees_with(&args);
        assert_eq!(got, callee_names(kept), "{args:?}");
        assert_eq!((got_limit, truncated), (limit, json!(true)), "{args:?}: total > limit");
        assert_eq!(
            human,
            format!("{head} ({kept} of 3):\n\n{SOURCE_HEAD}{}Showing {kept} of 3; pass --limit to widen.\n", callee_rows(kept)),
            "{args:?}"
        );
    }
}

#[test]
fn validation_a_nan_limit_lists_nothing_prints_null_and_is_not_truncated() {
    let _slot = process_slot(false);
    for args in [vec!["-l", "abc"], vec!["--limit=x1"], vec!["-l", "-"]] {
        let (got, limit, truncated, raw, human) = callees_with(&args);
        assert!(got.is_empty(), "{args:?}");
        assert_eq!((limit, truncated), (Value::Null, json!(false)), "{args:?}");
        assert!(raw.contains("\"limit\": null,"), "{args:?}: {raw}");
        assert_eq!(human, format!("\nCallees of \"source\" (3):\n\n{SOURCE_HEAD}"), "{args:?}");
    }
}

#[test]
fn validation_an_empty_limit_is_the_default_and_parse_int_reads_a_leading_integer() {
    let _slot = process_slot(false);
    for (args, limit) in [(vec!["--limit="], 20usize), (vec!["-l", "2.9"], 2), (vec!["-l", " 2"], 2), (vec!["-l", "2abc"], 2)] {
        let (got, got_limit, _, _, _) = callees_with(&args);
        assert_eq!(got_limit, json!(limit), "{args:?}");
        assert_eq!(got.len(), limit.min(3), "{args:?}");
    }
}

#[test]
fn validation_an_overflowing_limit_is_infinity_listed_in_full_and_printed_as_null() {
    let _slot = process_slot(false);
    let huge = format!("1{}", "0".repeat(400));
    for args in [vec!["-l".to_string(), huge.clone()], vec![format!("--limit=-{huge}")]] {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let (got, limit, truncated, raw, human) = callees_with(&args);
        assert_eq!(limit, Value::Null, "{args:?}");
        assert!(raw.contains("\"limit\": null,"), "{raw}");
        if args[0] == "-l" {
            assert_eq!((got.len(), truncated), (3, json!(false)));
            assert_eq!(got, callee_names(3));
            let expected = format!(
                "\nCallees of \"source\" (3):\n\n{SOURCE_HEAD}{}", callee_rows(3)
            );
            assert_eq!(human.trim_end_matches('\n'), expected.trim_end_matches('\n'));
        } else {
            assert_eq!((got.len(), truncated), (0, json!(true)));
            assert!(human.ends_with("Showing 0 of 3; pass --limit to widen.\n"), "{human}");
        }
    }
}

#[test]
fn validation_a_huge_finite_limit_prints_javascripts_digits() {
    let _slot = process_slot(false);
    for (digits, printed) in [("99999999999999999999", "100000000000000000000"), ("1000000000000000000000", "1e+21")] {
        let (got, _, truncated, raw, _) = callees_with(&["-l", digits]);
        assert_eq!((got.len(), truncated), (3, json!(false)), "{digits}");
        assert!(raw.contains(&format!("\"limit\": {printed},")), "{digits}: {raw}");
    }
}

/// `impact f0` on the chain with `args`: the JSON's `depth` (raw text too) and node count.
fn chain_impact(args: &[&str]) -> (Value, u64, String) {
    let (out, raw) = json_text(small(), "impact", "f0", args);
    (out["depth"].clone(), out["nodeCount"].as_u64().unwrap(), raw)
}

#[test]
fn validation_impact_depth_is_clamped_to_one_through_ten() {
    let _slot = process_slot(false);
    let huge = format!("1{}", "0".repeat(400));
    for (args, depth) in [
        (vec![], 2u64),
        (vec!["--depth="], 2),
        (vec!["-d", "0"], 1),
        (vec!["-d", "-3"], 1),
        (vec!["-d", "-0"], 1),
        (vec!["-d", "4"], 4),
        (vec!["-d", "99"], 10),
        (vec!["-d", huge.as_str()], 10),
    ] {
        // The chain: f0 and the `depth` functions above it.
        let (got, count, _) = chain_impact(&args);
        assert_eq!((got, count), (json!(depth), depth + 1), "{args:?}");
    }
}

#[test]
fn validation_a_nan_impact_depth_walks_the_default_depth_of_two() {
    let _slot = process_slot(false);
    // A known difference from the fork, for an argument no valid use sends: the fork's Math.min(Math.max(NaN, 1), 10)
    // is NaN, `depth >= NaN` never stops its walk (traversal.ts:88) and it prints null; the CLI passes no depth to the
    // impact tool, which walks its default depth of 2 and prints it.
    for args in [vec!["-d", "abc"], vec!["--depth=deep"]] {
        let (depth, count, raw) = chain_impact(&args);
        assert_eq!((depth, count), (json!(2), 3), "{args:?}: f0 and the two functions above it");
        assert!(raw.contains("\"depth\": 2,"), "{raw}");
    }
    let human = text(small(), "impact", "f0", &["-d", "abc"]);
    assert!(human.starts_with("\nImpact of changing \"f0\" — 3 affected symbols:\n\n"), "{human}");
}

// ---- refusals ----

#[test]
fn validation_each_command_needs_its_symbol_and_an_index() {
    let _slot = process_slot(false);
    let tmp = TempDir::new("cli-nav-graph-uninit");
    let path = tmp.path.to_str().unwrap();
    for command in COMMANDS {
        let missing = ccting(&tmp.path, &tmp.join("state"), &[], &[command, "-p", path]);
        let refused = Outcome { code: 1, out: String::new(), err: "error: missing required argument 'symbol'\n".into() };
        assert_eq!(missing, refused, "{command}");
        let uninit = ccting(&tmp.path, &tmp.join("state"), &[], &[command, "x", "-p", path]);
        let refused = Outcome { code: 1, out: String::new(), err: format!("{} Ting not initialized in {path}\n", G.err) };
        assert_eq!(uninit, refused, "{command}");
    }
}

// ---- commander's short-option forms (crates/cli-nav/src/nav_commands/support/parse_nav_args_tests.rs has the rules) ----

/// `args` as given, from `repo/`: exit 0, nothing on stderr, the parsed JSON answer.
fn json_argv(args: &[&str]) -> Value {
    let r = small().run(args);
    assert_eq!((r.code, r.err.as_str()), (0, ""), "{args:?}: {r:?}");
    fork_json(args[0], serde_json::from_str(&r.out).unwrap_or_else(|e| panic!("{args:?}: {e}: {}", r.out)))
}

#[test]
fn validation_a_short_value_flag_takes_the_rest_of_its_token() {
    let _slot = process_slot(false);
    let repo = small().repo_text();
    let attached_path = format!("-p{repo}");
    let out = json_argv(&["callees", "source", "-j", "-l2", attached_path.as_str()]);
    assert_eq!((&out["limit"], &out["truncated"]), (&json!(2), &json!(true)));
    assert_eq!(names(&out["callees"]), callee_names(2));
    let impact = json_argv(&["impact", "f0", "-j", "-d3"]);
    assert_eq!((&impact["depth"], &impact["nodeCount"]), (&json!(3), &json!(4)));
}

#[test]
fn validation_boolean_short_flags_combine_with_a_value_flag_last() {
    let _slot = process_slot(false);
    for args in [vec!["callees", "source", "-jl", "2"], vec!["callees", "source", "-jl2"]] {
        let out = json_argv(&args);
        assert_eq!((&out["limit"], &out["truncated"]), (&json!(2), &json!(true)), "{args:?}");
    }
    let impact = json_argv(&["impact", "f0", "-jd", "1"]);
    assert_eq!((&impact["depth"], &impact["nodeCount"]), (&json!(1), &json!(2)));
    let refused = small().run(&["callees", "source", "-jx"]);
    assert_eq!(refused, Outcome { code: 1, out: String::new(), err: "error: unknown option '-x'\n".into() });
}

#[test]
fn validation_a_negative_number_is_the_symbol_not_an_option() {
    let _slot = process_slot(false);
    let r = small().run(&["callers", "-5"]);
    assert_eq!((r.code, r.err.as_str()), (0, ""), "{r:?}");
    let out = fork_text("callers", &r.out);
    assert!(out.starts_with(&format!("{} Symbol \"-5\" not found", G.info)), "{out}");
}

// ---- help (commander's implicit -h, --help) ----

fn connections_help(command: &str, description: &str) -> String {
    format!(
        "Usage: {PROGRAM_NAME} {command} [options] <symbol>\n\n{description}\n\nOptions:\n\
         \x20 -p, --path <path>     Project path\n\
         \x20 -f, --file <path>     Narrow definitions by file path or suffix (no match:\n\
         \x20                       show all with a note)\n\
         \x20 -l, --limit <number>  Maximum results per definition (also caps the JSON\n\
         \x20                       union) (default: \"20\")\n\
         \x20 -j, --json            Output as JSON\n\
         \x20 -h, --help            display help for command\n"
    )
}

#[test]
fn validation_graph_help_is_commanders_on_stdout_with_status_zero_and_no_symbol_or_index_needed() {
    let _slot = process_slot(false);
    // commander 14 documented behaviour (inferred, not in the fork): the layout (padding, default, wrapping at 80
    // columns), stdout, status 0, and help winning over a missing symbol, an unknown option and extra arguments.
    let tmp = TempDir::new("cli-nav-graph-help");
    let impact = format!(
        "Usage: {PROGRAM_NAME} impact [options] <symbol>\n\nAnalyze what code is affected by changing a symbol\n\n\
         Edge confidence is a ranking of how the edge was bound, not a probability.\n\nOptions:\n\
         \x20 -p, --path <path>     Project path\n\
         \x20 -f, --file <path>     Narrow definitions by file path or suffix (no match:\n\
         \x20                       show all with a note)\n\
         \x20 -d, --depth <number>  Traversal depth (default: \"2\")\n\
         \x20 -j, --json            Output as JSON\n\
         \x20 -h, --help            display help for command\n"
    );
    for (command, help) in [
        ("callers", connections_help("callers", &format!("Find all functions/methods that call a specific symbol\n\n\
            Tokens saved: when the line is on, a text answer opens with\n\
            `[ccting] saved ≈ N tokens (estimate)`, an estimate of the reading it replaced\n\
            (the files holding the symbols it shows, at characters / 4, less the answer).\n\
            It is off by default; `savings_line = true` in ~/.config/ccting/config.toml,\n\
            CCTING_TOKENS_SAVED=1 or a session key turns it on.\n\
            --json carries the numbers in `saved`. Every estimate is logged to\n\
            ~/.local/state/ccting/savings.jsonl; `{PROGRAM_NAME} stats` sums them."))),
        ("callees", connections_help("callees", "Find all functions/methods called by a specific symbol")),
        ("impact", impact),
    ] {
        for args in [vec![command, "-h"], vec![command, "--help"], vec![command, "x", "-jh"], vec![command, "a", "b", "--bogus", "-h"]] {
            let got = ccting(&tmp.path, &tmp.join("state"), &[], &args);
            assert_eq!(got, Outcome { code: 0, out: help.clone(), err: String::new() }, "{args:?}");
        }
    }
}

#[test]
fn validation_help_after_a_double_dash_or_as_a_value_is_not_help() {
    let _slot = process_slot(false);
    // commander 14 documented behaviour (inferred, not in the fork).
    // `-l -h`: the limit is "-h", parseInt NaN, so the answer lists nothing under its count.
    let r = small().run(&["callers", "-l", "-h", "beta"]);
    let nan_limit = "\nCallers of \"beta\" (1):\n\nfunction beta (typescript) — color.ts:2\n";
    assert_eq!(r, answered("callers", nan_limit, &r));
    let r = small().run(&["callers", "beta", "--", "-h"]);
    assert_eq!(r, Outcome { code: 1, out: String::new(), err: "error: too many arguments for 'callers'. Expected 1 argument but got 2.\n".into() });
}

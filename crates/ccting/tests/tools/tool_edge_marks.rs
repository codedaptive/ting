// codechi:test rit
//! Explore marks uncertainty on each relationship and each flow hop line, and impact on each entry, from a real index.
use serde_json::json;
use ::shared::EdgeKind;
use ::tool_nav::handlers::impact::handle_impact::handle_impact;

use super::indexed_repo::IndexedRepo;
use super::tool_explore_calls::explore;

pub(crate) fn write_type_use(root: &std::path::Path, source: &str, target: &str, metadata: serde_json::Value) {
    write_edge(root, source, target, EdgeKind::References, metadata);
}

fn write_edge(root: &std::path::Path, source: &str, target: &str, kind: EdgeKind, metadata: serde_json::Value) {
    let store = ::store::Store::open_writer(&::store::location::database_path(root)).unwrap();
    let source = store.nodes_by_name(source).unwrap().into_iter().next().unwrap();
    let target = store.nodes_by_name(target).unwrap().into_iter().next().unwrap();
    let edge = ::shared::Edge {
        source: source.id,
        target: target.id,
        kind,
        metadata: metadata.as_object().cloned(),
        line: Some(source.start_line),
        column: None,
        provenance: None,
    };
    store.write_batch(&::store::StoreBatch { edges: &[edge], ..Default::default() }).unwrap();
}

macro_rules! name_only_impact_rows {
    ($($name:ident: $source:expr, $kind:ident, $metadata:expr => $marked:expr),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let repo = IndexedRepo::new("name-only-impact", &[
                ("target.ts", "export class Widget {}\nexport function localRunner() {}\n"),
                ("caller.ts", "export function runner() {}\n"),
            ]);
            write_edge(repo.root(), $source, "Widget", EdgeKind::$kind, $metadata);
            let result = handle_impact(&repo.project(), json!({"symbol":"Widget", "format":"json"}).as_object().unwrap(), None);
            let answer: serde_json::Value = serde_json::from_str(&result.content[0].text).unwrap();
            let edges = answer["definitions"][0]["edges"].as_array().unwrap();
            let edge = edges.iter().find(|edge| edge["kind"] == EdgeKind::$kind.as_str()).unwrap();
            assert_eq!(edge["nameOnly"] == true, $marked, "{answer}");
        }
    )+};
}

name_only_impact_rows!(
    zit_references_fuzzy_name_only: "runner", References, json!({"resolvedBy":"fuzzy", "confidence":0.5}) => true,
    zit_imports_exact_cross_file_name_only: "runner", Imports, json!({"resolvedBy":"exact-match"}) => true,
    zit_imports_exact_same_file_name_only: "localRunner", Imports, json!({"resolvedBy":"exact-match"}) => true,
    zit_references_function_ref_cross_file_name_only: "runner", References, json!({"resolvedBy":"function-ref"}) => true,
    zit_references_function_ref_same_file_not_name_only: "localRunner", References, json!({"resolvedBy":"function-ref"}) => false,
    zit_extends_fuzzy_name_only: "runner", Extends, json!({"resolvedBy":"fuzzy"}) => true,
);

#[test]
fn zit_suspects_ignore_name_only_non_calls_but_list_fuzzy_calls() {
    let repo = IndexedRepo::new("suspects-edge-kinds", &[
        ("caller.ts", "export function runner() {}\n"),
        ("targets.ts", "export class Imported {}\nexport class Referred {}\nexport class Extended {}\nexport function Called() {}\n"),
    ]);
    for (target, kind, metadata) in [
        ("Imported", EdgeKind::Imports, json!({"resolvedBy":"exact-match"})),
        ("Referred", EdgeKind::References, json!({"resolvedBy":"function-ref"})),
        ("Extended", EdgeKind::Extends, json!({"resolvedBy":"fuzzy"})),
        ("Called", EdgeKind::Calls, json!({"resolvedBy":"fuzzy", "confidence":0.5})),
    ] {
        write_edge(repo.root(), "runner", target, kind, metadata);
    }
    let text = repo.text("suspects", json!({"format":"json", "limit":"all"}));
    let answer: serde_json::Value = serde_json::from_str(&text).unwrap();
    let suspects = answer["suspects"].as_array().unwrap();
    let names: Vec<_> = suspects.iter().map(|s| s["targetName"].as_str().unwrap()).collect();
    assert_eq!(names, ["Called"], "{answer}");
}

macro_rules! type_use_marks_rows {
    ($($name:ident: $metadata:expr => $marked:expr),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let mut files = vec![
                ("target.ts".to_string(), "export class Widget {}\n".to_string()),
                ("caller.ts".to_string(), "export function runner() {}\n".to_string()),
            ];
            files.extend((0..500).map(|i| (format!("filler/{i}.ts"), "// filler\n".to_string())));
            let refs: Vec<_> = files.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
            let repo = IndexedRepo::new("type-use-marks", &refs);
            write_type_use(repo.root(), "runner", "Widget", $metadata);
            let text = explore(&repo, json!({"query":"runner Widget"}));
            let relationship = text.lines().find(|line| line.starts_with("- runner → Widget"))
                .unwrap_or_else(|| panic!("{text}"));
            assert_eq!(relationship.contains("[name only]"), $marked, "{relationship}");
        }
    )+};
}

type_use_marks_rows!(
    zit_type_use_marks_fuzzy: json!({"resolvedBy":"fuzzy", "confidence":0.5, "typeQualified":true}) => true,
    zit_type_use_marks_instance_certain: json!({"resolvedBy":"instance-method", "confidence":0.9, "typeQualified":true}) => false,
);

macro_rules! type_use_impact_rows {
    ($($name:ident: $metadata:expr => $marked:expr),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let repo = IndexedRepo::new("type-use-impact", &[
                ("target.ts", "export class Widget {}\n"),
                ("caller.ts", "export function runner() {}\n"),
            ]);
            write_type_use(repo.root(), "runner", "Widget", $metadata);
            let result = handle_impact(&repo.project(), json!({"symbol":"Widget", "format":"json"}).as_object().unwrap(), None);
            let answer: serde_json::Value = serde_json::from_str(&result.content[0].text).unwrap();
            let edges = answer["definitions"][0]["edges"].as_array().unwrap();
            let edge = edges.iter().find(|edge| edge["kind"] == "references").unwrap();
            assert_eq!(edge["nameOnly"] == true, $marked, "{answer}");
        }
    )+};
}

type_use_impact_rows!(
    zit_type_use_impact_fuzzy: json!({"resolvedBy":"fuzzy", "confidence":0.5, "typeQualified":true}) => true,
    zit_type_use_impact_instance_certain: json!({"resolvedBy":"instance-method", "confidence":0.9, "typeQualified":true}) => false,
);

#[test]
fn zit_edge_marks_on_explore_impact_and_flow() {
    let mut files = vec![
        ("bench/http-cluster/worker.lua".to_string(), "local function httpDecoder(emit)\n  return emit(err)\nend\n".to_string()),
        ("deps/core.lua".to_string(), "local Emitter = {}\nfunction Emitter:emit(name, ...)\nend\n".to_string()),
        ("Decl.swift".to_string(), "extension Substring {\nfunc hasSuffix(_ suffix: String) -> Bool { true }\n}\n".to_string()),
        ("Use.swift".to_string(), "func swiftRunner() {\nprefix.hasSuffix(\" .\")\n}\n".to_string()),
        ("target.ts".to_string(), "export function crossTarget() { return 1; }\n".to_string()),
        ("caller.ts".to_string(), "export function crossCaller() { crossTarget(); }\nexport function localCaller() { localTarget(); }\nexport function localTarget() { return 1; }\nexport function chainStart() { crossCaller(); }\n".to_string()),
        ("src/extra/fts3/fts3_tokenizer.h".to_string(), "typedef struct sqlite3_tokenizer sqlite3_tokenizer;\n\nstruct sqlite3_tokenizer {\n  int iVersion;\n};\n".to_string()),
        ("src/extra/fts3/FMDatabase+FTS3.m".to_string(), "#import \"fts3_tokenizer.h\"\n\ntypedef struct FMDBTokenizer\n{\n    sqlite3_tokenizer base;\n    int delegate;\n} FMDBTokenizer;\n".to_string()),
    ];
    // Relationships are enabled only from 500 indexed files up.
    files.extend((0..500).map(|i| (format!("filler/file{i}.ts"), "// filler\n".to_string())));
    let refs: Vec<_> = files.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
    let repo = IndexedRepo::new("edge-marks", &refs);
    let project = repo.project();
    let store = project.graph().store();
    // Lua's bare call to a method takes fuzzy 0.5; Swift's lone untyped receiver takes 0.7.
    let cases = [
        ("httpDecoder", "emit", "fuzzy", 0.5, "- httpDecoder → emit [name only] [low confidence 0.5]"),
        ("crossCaller", "crossTarget", "exact-match", 0.9, "- crossCaller → crossTarget [name only]"),
        ("localCaller", "localTarget", "exact-match", 0.9, "- localCaller → localTarget"),
        ("swiftRunner", "hasSuffix", "instance-method", 0.7, "- swiftRunner → hasSuffix [name only] [low confidence 0.7]"),
    ];
    for (source, target, resolved_by, confidence, _) in cases {
        let from = store.nodes_by_name(source).unwrap().into_iter().next().unwrap();
        let to = store.nodes_by_name(target).unwrap().into_iter().next().unwrap();
        let edges = store.edges_out(&from.id, &[EdgeKind::Calls]).unwrap();
        let edge = edges.iter().find(|edge| edge.target == to.id)
            .unwrap_or_else(|| panic!("missing {source} → {target}: {edges:?}"));
        let metadata = edge.metadata.as_ref().unwrap();
        assert_eq!(metadata["resolvedBy"], resolved_by, "{source} → {target}");
        assert_eq!(metadata["confidence"], confidence, "{source} → {target}");
        if source == "crossCaller" { assert_ne!(from.file_path, to.file_path); }
        if source == "localCaller" { assert_eq!(from.file_path, to.file_path); }
    }
    let mut failures = Vec::new();
    for (source, target, _, _, expected) in cases {
        let answer = explore(&repo, json!({"query": format!("{source} {target}")}));
        let relationships = answer.split("**Relationships**").nth(1)
            .unwrap_or_else(|| panic!("no Relationships for {source}: {answer}"));
        if !relationships.lines().any(|line| line == expected) {
            failures.push(format!("{source} → {target}: expected {expected:?}\n{relationships}"));
        }
    }
    for (symbol, expected, own_mark) in [
        ("crossTarget", "crossCaller:1 [reached only through uncertain edges]", "crossTarget:1 [reached only through uncertain edges]"),
        ("localTarget", "localCaller:2", "localTarget:3 [reached only through uncertain edges]"),
    ] {
        let args = json!({"symbol": symbol});
        let result = handle_impact(&project, args.as_object().unwrap(), None);
        let text = &result.content[0].text;
        let entries = text.lines().flat_map(|line| line.split(", "));
        if result.is_error || !entries.into_iter().any(|entry| entry == expected) || text.contains(own_mark) {
            failures.push(format!("impact {symbol}: expected entry {expected:?}, own entry unmarked; got {text}"));
        }
    }
    for (query, from, expected, to) in [
        ("chainStart crossCaller crossTarget", "2. crossCaller (caller.ts:1)", "   ↓ calls [name only]", "3. crossTarget (target.ts:1)"),
        ("chainStart crossCaller crossTarget", "1. chainStart (caller.ts:4)", "   ↓ calls", "2. crossCaller (caller.ts:1)"),
    ] {
        let answer = explore(&repo, json!({"query": query}));
        let flow = answer.split("**Flow (call path among the symbols you queried)**").nth(1).unwrap_or("");
        let lines: Vec<_> = flow.lines().collect();
        if !lines.windows(3).any(|window| window == [from, expected, to]) {
            failures.push(format!("flow {from} → {to}: expected {expected:?}; got {answer}"));
        }
    }
    for (source, target, expected) in [
        ("FMDBTokenizer", "sqlite3_tokenizer", "- FMDBTokenizer → sqlite3_tokenizer [name only] [low confidence 0.7]"),
    ] {
        let from = store.nodes_by_name(source).unwrap().into_iter().find(|node| node.file_path.ends_with(".m"));
        let targets: Vec<_> = store.nodes_by_name(target).unwrap().into_iter().map(|node| node.id).collect();
        match from {
            Some(from) => {
                let edges = store.edges_out(&from.id, &[EdgeKind::References]).unwrap();
                match edges.iter().find(|edge| targets.contains(&edge.target)).and_then(|edge| edge.metadata.as_ref()) {
                    Some(metadata) if metadata["resolvedBy"] == "exact-match" && metadata["confidence"] == 0.7 => {},
                    metadata => failures.push(format!("low-only metadata: expected exact-match, 0.7; got {metadata:?}; edges {edges:?}")),
                }
            },
            None => failures.push(format!("low-only metadata: no {source} node in the .m file")),
        }
        let answer = explore(&repo, json!({"query": format!("{source} {target}")}));
        let relationships = answer.split("**Relationships**").nth(1).unwrap_or("");
        if !relationships.lines().any(|line| line == expected) {
            failures.push(format!("low-only relationship: expected {expected:?}; got {answer}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

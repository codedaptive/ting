// codechi:test rit
//! `answer_implementations` on a real store (fork 4fdda779 src/bin/codegraph.ts:2923-2998), read
//! in one state of the index and naming it (SPEC-ting-server rules 53 and 54). From a finished
//! index, with no completeness: the not-found
//! answer with the top search names (2925-2928) and the not-a-type sentence (2929-2933), each
//! followed by a blank line and the `Index:` line of the state read, or under `--json` one object
//! of `message` and `indexState`; the `--file` miss note (2936-2939); the JSON (2968-2983) and
//! text (2984-2998) answers for an interface with one implementor, ending with `indexState` or the
//! `Index:` line; and a shown file that differs on disk, named by `Stale:` or `staleFiles`. From an
//! unfinished index, the found and not-found answers carry `incomplete-index` alone (rule 56).

use super::answer_implementations;
use crate::nav_commands::support::{set_index_job, NavArgs};
use ::cli_support::UNICODE_GLYPHS as G;
use ::shared::{Edge, FileRecord, Language, Node};
use ::store::StateRead;
use ::tool_support::project::test_project::{file_record, TestProject};
use serde_json::{json, Value};
use std::path::Path;

fn node(id: &str, kind: &str, name: &str, path: &str, line: u32) -> Node {
    serde_json::from_value(json!({
        "id": id, "kind": kind, "name": name, "qualifiedName": name, "filePath": path,
        "language": "typescript", "startLine": line, "endLine": line, "startColumn": 0, "endColumn": 0, "updatedAt": 0,
    }))
    .unwrap()
}

/// `interface Shape` (shapes.ts:1), `class Square implements Shape` (shapes.ts:2), `function measure`
/// (shapes.ts:4), and a second `interface Shape` (other.ts:1) with no implementor, in a finished index.
fn project() -> TestProject {
    project_with("nav-implementations-answer", &[], true)
}

/// The project's rows and `files`, in an index whose last job finished or, when not `finished`, was begun and never
/// finished.
fn project_with(label: &str, files: &[FileRecord], finished: bool) -> TestProject {
    let nodes = [
        node("shape", "interface", "Shape", "shapes.ts", 1),
        node("square", "class", "Square", "shapes.ts", 2),
        node("measure", "function", "measure", "shapes.ts", 4),
        node("other-shape", "interface", "Shape", "other.ts", 1),
    ];
    let edges: Vec<Edge> =
        vec![serde_json::from_value(json!({"source": "square", "target": "shape", "kind": "implements"})).unwrap()];
    let p = TestProject::with_rows(label, &nodes, &edges, files, true);
    set_index_job(p.root(), finished);
    p
}

fn run(symbol: &str, options: &[(&str, &str)]) -> (i32, String) {
    run_on(&project(), symbol, options)
}

fn run_on(p: &TestProject, symbol: &str, options: &[(&str, &str)]) -> (i32, String) {
    let project = p.open();
    let args = NavArgs {
        options: options.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        positionals: vec![symbol.to_string()],
    };
    let mut out = Vec::new();
    let status = answer_implementations(&project, p.root(), &args, &G, &mut out).unwrap();
    project.close().unwrap();
    (status, String::from_utf8(out).unwrap())
}

/// `text`, a JSON answer read from one layer, with that layer's folder, which must be the project
/// `root`, written `<root>`.
fn masked(text: &str, root: &Path) -> String {
    let value: Value = serde_json::from_str(text).unwrap_or_else(|e| panic!("{e}: {text}"));
    let folder = value["indexState"][0]["folder"].as_str().unwrap_or_else(|| panic!("{text}"));
    assert!(Path::new(folder).ends_with(root.file_name().unwrap()), "{folder}");
    text.replace(folder, "<root>")
}

mod integration {
    use super::*;

    /// The write count of `p`'s one layer, read from its index, which records no revision.
    fn writes(p: &TestProject) -> u64 {
        let opened = p.open();
        let StateRead::Read { states, .. } = opened.read_state(|_| Ok(())).unwrap() else { panic!("unsettled") };
        opened.close().unwrap();
        assert_eq!(states[0].recorded_revision, None);
        states[0].writes
    }

    /// The blank line and the `Index:` line of a text answer from `p`'s index.
    fn index(p: &TestProject) -> String {
        format!("\n\nIndex: no revision write {}\n", writes(p))
    }

    /// The guidance object `--json` answers in place of entries from `p`'s index, `message` written as in JSON.
    fn guidance(p: &TestProject, message: &str) -> String {
        format!(
            "{{\n  \"message\": \"{}\",\n  \"indexState\": [\n    {{\n      \
             \"folder\": \"<root>\",\n      \"revision\": null,\n      \"writes\": {}\n    \
             }}\n  ]\n}}\n",
            message.replace('"', "\\\""),
            writes(p)
        )
    }

    #[test]
    fn zit_an_unknown_symbol_is_an_info_answer_with_the_searchs_names() {
        let p = project();
        let line = format!("{} Symbol \"Squar\" not found in the index — did you mean: Square?", G.info);
        assert_eq!(run_on(&p, "Squar", &[]), (0, format!("{line}{}", index(&p))));
        let (status, text) = run_on(&p, "Squar", &[("--json", "true")]);
        assert_eq!((status, masked(&text, p.root())), (0, guidance(&p, &line)));
    }

    #[test]
    fn zit_a_symbol_that_is_not_a_type_says_so() {
        let p = project();
        let line = format!(
            "{} \"measure\" is function measure (typescript) — shapes.ts:4 — not a type something \
             can implement or extend.",
            G.info
        );
        assert_eq!(run_on(&p, "measure", &[]), (0, format!("{line}{}", index(&p))));
        let (status, text) = run_on(&p, "measure", &[("--json", "true")]);
        assert_eq!((status, masked(&text, p.root())), (0, guidance(&p, &line)));
    }

    #[test]
    fn zit_a_file_no_definition_matches_prints_the_note_and_every_definition() {
        let (status, text) = run("Shape", &[("--file", "nope.ts")]);
        assert_eq!(status, 0);
        assert!(text.starts_with(&format!(
            "{} no definition of \"Shape\" matches file \"nope.ts\" — showing all definitions instead.\n",
            G.warn
        )), "{text}");
        assert!(text.contains(
            "\nImplementations of interface Shape (typescript) — shapes.ts:1 — 1 direct:\n\n  class     Square  implements  shapes.ts:2\n\n"
        ), "{text}");
        assert!(text.contains(
            "\nImplementations of interface Shape (typescript) — other.ts:1 — 0 direct:\n\n  (none in the index)\n\n"
        ), "{text}");
    }

    #[test]
    fn zit_the_text_answer_lists_the_implementor() {
        let p = project();
        assert_eq!(
            run_on(&p, "Shape", &[("--file", "shapes.ts")]),
            (
                0,
                format!(
                    "\nImplementations of interface Shape (typescript) — shapes.ts:1 — 1 direct:\n\
                     \n  class     Square  implements  shapes.ts:2{}",
                    index(&p)
                )
            )
        );
    }

    #[test]
    fn zit_the_json_answer_has_the_forks_shape() {
        let p = project();
        let (status, text) = run_on(&p, "Shape", &[("--file", "shapes.ts"), ("--json", "true")]);
        assert_eq!(status, 0);
        let expected = r#"{
  "symbol": "Shape",
  "depth": 1,
  "targets": [
    {
      "name": "Shape",
      "kind": "interface",
      "filePath": "shapes.ts",
      "startLine": 1,
      "id": "shape",
      "qualifiedName": "Shape",
      "language": "typescript"
    }
  ],
  "ambiguous": false,
  "file": "shapes.ts",
  "filteredOut": false,
  "definitions": [
    {
      "definition": {
        "name": "Shape",
        "kind": "interface",
        "filePath": "shapes.ts",
        "startLine": 1,
        "id": "shape",
        "qualifiedName": "Shape",
        "language": "typescript"
      },
      "roots": [
        "shape"
      ],
      "directSubtypes": 1,
      "bounded": false,
      "implementations": [
        {
          "name": "Square",
          "kind": "class",
          "filePath": "shapes.ts",
          "startLine": 2,
          "qualifiedName": "Square",
          "language": "typescript",
          "relation": "implements",
          "depth": 1,
          "test": false,
          "synthesized": false
        }
      ]
    }
  ],
  "indexState": [
    {
      "folder": "<root>",
      "revision": null,
      "writes": "#;
        assert_eq!(masked(&text, p.root()), format!("{expected}{}\n    }}\n  ]\n}}\n", writes(&p)));
    }

    #[test]
    fn zit_a_shown_file_that_differs_on_disk_is_named_stale() {
        let records = [file_record("shapes.ts", Language::Typescript, 3)];
        let p = project_with("nav-implementations-stale", &records, true);
        std::fs::write(p.root().join("shapes.ts"), "interface Shape {}\n").unwrap();
        let (status, text) = run_on(&p, "Shape", &[("--file", "shapes.ts")]);
        assert_eq!(status, 0);
        let end = format!("shapes.ts:2\n\nStale: shapes.ts\nIndex: no revision write {}\n", writes(&p));
        assert!(text.ends_with(&end), "{text}");
        let (status, text) = run_on(&p, "Shape", &[("--file", "shapes.ts"), ("--json", "true")]);
        assert_eq!(status, 0);
        let value: Value = serde_json::from_str(&text).unwrap();
        let keys: Vec<&str> = value.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(keys.last().copied(), Some("staleFiles"), "{text}");
        assert_eq!(value["staleFiles"], json!(["shapes.ts"]), "{text}");
    }

    #[test]
    fn zit_an_unfinished_index_gives_incomplete_index_alone() {
        let p = project_with("nav-implementations-unfinished", &[], false);
        let unfinished = "the index's last build or sync did not finish";
        let end = format!("\n\nMay be missing edges: {unfinished}\nIndex: no revision write {}\n", writes(&p));
        let completeness = json!({"complete": false, "reasons": [{"kind": "incomplete-index", "detail": unfinished}]});
        let rows: [(&str, &str, &[(&str, &str)], String); 2] = [
            ("found", "Shape", &[("--file", "shapes.ts")], format!("implements  shapes.ts:2{end}")),
            ("not found", "Squar", &[], format!("not found in the index — did you mean: Square?{end}")),
        ];
        for (case, symbol, options, text_end) in rows {
            let (status, text) = run_on(&p, symbol, options);
            assert!(status == 0 && text.ends_with(&text_end), "{case}: {text}");
            let (status, text) = run_on(&p, symbol, &[options, &[("--json", "true")]].concat());
            let value: Value = serde_json::from_str(&text).unwrap();
            let keys: Vec<&str> = value.as_object().unwrap().keys().map(String::as_str).collect();
            assert_eq!((status, &keys[keys.len() - 2..]), (0, &["completeness", "indexState"][..]), "{case}: {text}");
            assert_eq!(value["completeness"], completeness, "{case}");
        }
    }
}

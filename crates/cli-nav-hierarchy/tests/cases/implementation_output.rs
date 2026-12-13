use super::*;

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

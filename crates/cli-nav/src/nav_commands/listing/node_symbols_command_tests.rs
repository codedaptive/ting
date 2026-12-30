// codechi:test rit
mod integration {
    use crate::nav_commands::nav_cli_command_tests::integration::serve;
    use ::index::{build_project_index, IndexOptions};
    use ::shared::test_support::TempDir;
    use ::store::location::database_path;
    use ::tool_node::handlers::node::handle_node;
    use ::tool_support::project::IndexedProject;
    use serde_json::{json, Value};
    use std::time::Duration;

    fn indexed(label: &str, source: Option<&str>) -> TempDir {
        let dir = TempDir::new(label);
        if let Some(source) = source {
            std::fs::create_dir_all(dir.join("src")).unwrap();
            std::fs::write(dir.join("src/big.ts"), source).unwrap();
        }
        let db = database_path(&dir.path);
        std::fs::create_dir_all(db.parent().unwrap()).unwrap();
        let built = build_project_index(&dir.path, &db, &IndexOptions { files: Some(&::source_files::DiskFileSource), ..IndexOptions::default() }, Duration::from_secs(30), &mut |_| {}, None).unwrap();
        assert!(built.success, "{built:?}");
        dir
    }

    fn json_node(dir: &TempDir, extra: &[&str]) -> Value {
        let mut args = vec!["-p", dir.path.to_str().unwrap()];
        args.extend_from_slice(extra);
        let (status, out, err) = serve("node", &args, &dir.path);
        assert_eq!((status, err.as_str()), (0, ""), "{out}");
        let object = out.strip_suffix('\n').expect("JSON must end in a newline");
        assert!(!object.ends_with('\n'));
        serde_json::from_str(object).unwrap()
    }

    #[test]
    fn zit_node_symbols_json_indexed_file() {
        let mut source = String::from("class Widget {\n  work() {\n    return 1;\n  }\n}\n");
        for n in 0..250 {
            source.push_str(&format!("function f{n}() {{\n  return {n};\n}}\n"));
        }
        let dir = indexed("node-symbols-large", Some(&source));
        let project = IndexedProject::open(&dir.path).unwrap();
        for (path, expected) in [("BIG.TS", vec!["src/big.ts"]), ("missing.ts", vec![])] {
            let mut files = Vec::new();
            assert_eq!(super::super::node_symbols_command(&project, path, &mut files, &mut Vec::new()), Ok(0));
            assert_eq!(files, expected, "{path}");
        }
        let text = handle_node(&project, json!({"file": "src/big.ts", "symbolsOnly": true}).as_object().unwrap(), None);
        project.close().unwrap();
        assert!(text.content[0].text.contains("+52 more"), "{}", text.content[0].text);
        for (flag, path, extra) in [
            ("--json", "./src/big.ts", vec!["--limit", "1", "--offset", "9"]),
            ("-j", "BIG.TS", vec![]),
        ] {
            let mut args = vec!["--file", path, "--symbols-only", flag];
            args.extend(extra);
            let result = json_node(&dir, &args);
            assert_eq!(result.as_object().unwrap().keys().map(String::as_str).collect::<Vec<_>>(), ["path", "indexed", "symbols", "saved"]);
            assert_eq!(result["path"], "src/big.ts");
            assert_eq!(result["indexed"], true);
            let symbols = result["symbols"].as_array().unwrap();
            assert_eq!(symbols.len(), 252);
            for symbol in symbols {
                assert_eq!(symbol.as_object().unwrap().keys().map(String::as_str).collect::<Vec<_>>(), ["name", "kind", "qualifiedName", "startLine", "endLine"]);
            }
            assert!(symbols.windows(2).all(|pair| pair[0]["startLine"].as_u64().unwrap() <= pair[1]["startLine"].as_u64().unwrap()));
            for (index, expected) in [
                (0, json!({"name":"Widget", "kind":"class", "qualifiedName":"Widget", "startLine":1, "endLine":5})),
                (1, json!({"name":"work", "kind":"method", "qualifiedName":"Widget::work", "startLine":2, "endLine":4})),
                (2, json!({"name":"f0", "kind":"function", "qualifiedName":"f0", "startLine":6, "endLine":8})),
                (251, json!({"name":"f249", "kind":"function", "qualifiedName":"f249", "startLine":753, "endLine":755})),
            ] {
                assert_eq!(symbols[index], expected);
            }
        }
    }

    #[test]
    fn zit_node_symbols_json_missing_file() {
        for dir in [indexed("node-symbols-missing", Some("function present() {}\n")), indexed("node-symbols-empty", None)] {
            assert_eq!(json_node(&dir, &["--file", "nope/missing.ts", "--symbols-only", "--json"]), json!({
                "path":"nope/missing.ts", "indexed":false, "symbols":[],
                "saved": {"files":0, "baseline_chars":0, "output_chars":0, "baseline_tokens":0,
                          "output_tokens":0, "tokens_saved":0, "percent":0}
            }));
        }
    }
}

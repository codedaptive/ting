use super::*;

#[test]
fn zit_no_files_is_informational_unless_quiet() {
    let dir = indexed("affected-empty", &[]);
    assert_eq!(run(&[], &dir.path, ""), (0, format!("{} No files provided. Use file arguments or --stdin.\n", ASCII_GLYPHS.info), String::new()));
    assert_eq!(run(&["--quiet"], &dir.path, ""), (0, String::new(), String::new()));
}

#[test]
fn zit_stdin_is_trimmed_and_appended_after_positional_files() {
    let dir = indexed("affected-stdin", &[]);
    let (status, out, err) = run(&["src/first.ts", "--stdin", "--json"], &dir.path, "  ./src/second.ts  \n\n src/third.ts \r\n");
    assert_eq!((status, err.as_str()), (0, ""));
    let mut answer: serde_json::Value = serde_json::from_str(&out).unwrap();
    // The fixture is an empty index whose one build finished, so nothing applies a rule 46 reason; its one
    // layer's revision and count are the build's, so rule 53's index state is pinned by its keys.
    let state = answer.as_object_mut().unwrap().remove("indexState").unwrap();
    let layers = state.as_array().unwrap();
    let keys: Vec<&str> = layers[0].as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!((layers.len(), keys), (1, vec!["folder", "revision", "writes"]), "{out}");
    assert_eq!(
        answer,
        serde_json::json!({
            "changedFiles": ["src/first.ts", "src/second.ts", "src/third.ts"],
            "affectedTests": [],
            "totalDependentsTraversed": 0,
            "basis": "graph-reachability",
            "completeness": {"complete": true, "reasons": []}
        })
    );
}

#[test]
fn zit_invalid_filter_reports_pattern_and_exits() {
    let dir = indexed("affected-invalid-filter", &[]);
    let (status, out, err) = run(&["src/a.ts", "--filter", "["], &dir.path, "");
    assert_eq!((status, out.as_str()), (1, ""));
    assert!(err.starts_with(&format!("{} Invalid --filter pattern \"[\": ", ASCII_GLYPHS.err)), "{err}");
    assert!(err.ends_with('\n'));
}

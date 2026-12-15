//! The grep command's answer in the server, over a project with one changed source file.

mod integration {
    use cli_host_grep::GrepCliCommand;
    use cli_support_terminal::{GlyphChoice, ASCII_GLYPHS};
    use project_fake::{FakeProject, Table};
    use tool_protocol::{CliCommand, CliCommandCall, CliCommandRequest};
    use shared_model::Language;
    use graph_data::StateRead;
    use std::sync::Arc;
    use tool_grep_render::{format_grep_result, grep_result_json, zero_hit_note};
    use tool_grep_index::grep_index;
    use tool_support_grep::GrepOptions;

    /// The server's answer to `grep <args>` for the index at `root`: exit code, stdout, stderr.
    fn run(args: &[&str], project: &Arc<FakeProject>) -> (i32, String, String) {
        let root = &project.root;
        let request = CliCommandRequest {
            command: "grep".into(),
            args: args.iter().map(|arg| arg.to_string()).collect(),
            launch_dir: root.to_path_buf(),
            start: root.to_path_buf(),
            start_is_root: false,
            folder: None,
            glyphs: serde_json::json!(GlyphChoice::of(&ASCII_GLYPHS)),
            env: Default::default(),
            stdin: None,
        };
        let mut table = Table::default();
        table.register(None, project.clone());
        let projects = Arc::new(table);
        let answer = GrepCliCommand.answer(&CliCommandCall { request: &request, index_root: root.to_path_buf(), projects, fresh_sync: None });
        (answer.exit_code, answer.stdout, answer.stderr)
    }

    fn fixture() -> Arc<FakeProject> {
        let files = [project_fake::record("src/app.ts", Language::Typescript, "", 0)];
        let rows = graph_data::StoreBatch { files: &files, ..Default::default() };
        let mut project = FakeProject::with_rows("/repo", &rows).unwrap();
        project.put("src/app.ts", "TOKEN MixedCase remap(verb: -dash\n");
        Arc::new(project)
    }

    /// The write count of `p`'s one layer, read from its index, which records no revision.
    fn layer_writes(p: &Arc<FakeProject>) -> u64 {
        let StateRead::Read { states, .. } = (p.as_ref() as &dyn tool_protocol::ProjectHandle).read_state(|_| Ok(())).unwrap() else { panic!("unsettled") };
        assert_eq!(states[0].recorded_revision, None);
        states[0].writes
    }

    #[test]
    fn fixed_search_accepts_regex_metacharacters_and_dash_patterns() {
        let p = fixture();
        let opts = GrepOptions { fixed: true, ..Default::default() };
        let result = grep_index(p.as_ref(), "remap(verb:", &opts).unwrap();
        assert!(result.total_hits > 0);
        assert_eq!(run(&["remap(verb:", "--fixed"], &p), (0, format!("{}\nStale: src/app.ts\nIndex: no revision write {}\n", format_grep_result(&result), layer_writes(&p)), String::new()));
        let (code, out, err) = run(&["remap(verb:"], &p);
        assert_eq!((code, out.as_str()), (1, ""));
        assert!(err.starts_with("✗ invalid pattern \"remap(verb:\": "));
        assert!(err.ends_with('\n'));
        let opts = GrepOptions { fixed: true, ..Default::default() };
        let result = grep_index(p.as_ref(), "-dash", &opts).unwrap();
        assert!(result.total_hits > 0);
        assert_eq!(run(&["--fixed", "--", "-dash"], &p), (0, format!("{}\nStale: src/app.ts\nIndex: no revision write {}\n", format_grep_result(&result), layer_writes(&p)), String::new()));
    }

    #[test]
    fn zero_hits_are_a_text_note_or_an_empty_json_answer() {
        let p = fixture();
        let result = grep_index(p.as_ref(), "zzzNoSuchThing", &GrepOptions::default()).unwrap();
        assert_eq!(result.total_hits, 0);
        assert_eq!(run(&["zzzNoSuchThing"], &p), (0, String::new(), format!("{}\n\nIndex: no revision write {}\n", zero_hit_note(&result), layer_writes(&p))));
        let (code, out, err) = run(&["zzzNoSuchThing", "--json"], &p);
        let json: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!((code, err.as_str()), (0, ""));
        assert_eq!(json["totalHits"], 0);
        assert_eq!(json["groups"], serde_json::json!([]));
        assert_eq!(json["filesSearched"], 1);
        assert_eq!(json["indexState"], serde_json::json!([{ "folder": "", "revision": null, "writes": layer_writes(&p) }]));
        assert!(json.get("staleFiles").is_none());
    }

    #[test]
    fn rit_json_hits_print_formatted_json_and_newline() {
        let p = fixture();
        let opts = GrepOptions { in_prefix: Some("src".into()), ..Default::default() };
        let result = grep_index(p.as_ref(), "TOKEN", &opts).unwrap();
        assert!(result.total_hits > 0);
        let body = grep_result_json(&result);
        let folder = r#""""#;
        let writes = layer_writes(&p);
        let expected = format!("{},\n  \"indexState\": [\n    {{\n      \"folder\": {folder},\n      \"revision\": null,\n      \"writes\": {writes}\n    }}\n  ],\n  \"staleFiles\": [\n    \"src/app.ts\"\n  ]\n}}\n", body.trim_end_matches('}').trim_end());
        assert_eq!(run(&["TOKEN", "--in", "src", "--json"], &p), (0, expected, String::new()));
    }

    #[test]
    fn rit_unknown_scope_is_an_error() {
        let p = fixture();
        assert_eq!(run(&["TOKEN", "--in", "src/nope"], &p), (1, String::new(), "✗ nothing indexed under \"src/nope/\" (or any path prefix)\n".into()));
    }

    #[test]
    fn rit_command_passes_pattern_and_multiple_options() {
        let p = fixture();
        let opts = GrepOptions { in_prefix: Some("src".into()), ignore_case: true, ..Default::default() };
        let result = grep_index(p.as_ref(), "token", &opts).unwrap();
        assert!(result.total_hits > 0);
        assert_eq!(run(&["-i", "--in", "src", "token", "-p", p.root.to_str().unwrap()], &p), (0, format!("{}\nStale: src/app.ts\nIndex: no revision write {}\n", format_grep_result(&result), layer_writes(&p)), String::new()));
    }

}

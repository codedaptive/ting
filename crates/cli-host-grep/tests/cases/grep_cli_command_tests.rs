//! The grep command's answer in the server, over a real index opened through a server table.

mod integration {
    use cli_host_grep::GrepCliCommand;
    use cli_support::{GlyphChoice, ASCII_GLYPHS};
    use server_core::projects::OpenProjects;
    use tool_protocol::{CliCommand, CliCommandCall, CliCommandRequest};
    use shared::Language;
    use graph_data::StateRead;
    use std::path::Path;
    use std::sync::Arc;
    use tool_support_project::open_indexed_project;
    use tool_grep::grep::{format::{format_grep_result, grep_result_json, zero_hit_note}, grep_index};
    use tool_support_project::test_project::TestProject;
use tool_support::text_search::GrepOptions;

    /// The server's answer to `grep <args>` for the index at `root`: exit code, stdout, stderr.
    fn run(args: &[&str], root: &Path) -> (i32, String, String) {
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
        let projects = Arc::new(OpenProjects::new(Arc::new(open_indexed_project), None));
        let answer = GrepCliCommand.answer(&CliCommandCall { request: &request, index_root: root.to_path_buf(), projects, fresh_sync: None });
        (answer.exit_code, answer.stdout, answer.stderr)
    }

    fn fixture() -> TestProject {
        let project = TestProject::new("cli-grep", &[("src/app.ts", Language::Typescript, 2)], false);
        std::fs::create_dir_all(project.root().join("src")).unwrap();
        std::fs::write(project.root().join("src/app.ts"), "TOKEN MixedCase remap(verb: -dash\n").unwrap();
        project
    }

    /// The write count of `p`'s one layer, read from its index, which records no revision.
    fn layer_writes(p: &TestProject) -> u64 {
        let opened = p.open();
        let StateRead::Read { states, .. } = (&opened as &dyn tool_protocol::ProjectHandle).read_state(|_| Ok(())).unwrap() else { panic!("unsettled") };
        opened.close().unwrap();
        assert_eq!(states[0].recorded_revision, None);
        states[0].writes
    }

    #[test]
    fn fixed_search_accepts_regex_metacharacters_and_dash_patterns() {
        let p = fixture();
        let opts = GrepOptions { fixed: true, ..Default::default() };
        let result = grep_index(&p.open(), "remap(verb:", &opts).unwrap();
        assert!(result.total_hits > 0);
        assert_eq!(run(&["remap(verb:", "--fixed"], p.root()), (0, format!("{}\nStale: src/app.ts\nIndex: no revision write {}\n", format_grep_result(&result), layer_writes(&p)), String::new()));
        let (code, out, err) = run(&["remap(verb:"], p.root());
        assert_eq!((code, out.as_str()), (1, ""));
        assert!(err.starts_with("✗ invalid pattern \"remap(verb:\": "));
        assert!(err.ends_with('\n'));
        let opts = GrepOptions { fixed: true, ..Default::default() };
        let result = grep_index(&p.open(), "-dash", &opts).unwrap();
        assert!(result.total_hits > 0);
        assert_eq!(run(&["--fixed", "--", "-dash"], p.root()), (0, format!("{}\nStale: src/app.ts\nIndex: no revision write {}\n", format_grep_result(&result), layer_writes(&p)), String::new()));
    }

    #[test]
    fn zero_hits_are_a_text_note_or_an_empty_json_answer() {
        let p = fixture();
        let result = grep_index(&p.open(), "zzzNoSuchThing", &GrepOptions::default()).unwrap();
        assert_eq!(result.total_hits, 0);
        assert_eq!(run(&["zzzNoSuchThing"], p.root()), (0, String::new(), format!("{}\n\nIndex: no revision write {}\n", zero_hit_note(&result), layer_writes(&p))));
        let (code, out, err) = run(&["zzzNoSuchThing", "--json"], p.root());
        let json: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!((code, err.as_str()), (0, ""));
        assert_eq!(json["totalHits"], 0);
        assert_eq!(json["groups"], serde_json::json!([]));
        assert_eq!(json["filesSearched"], 1);
        assert_eq!(json["indexState"], serde_json::json!([{ "folder": p.root(), "revision": null, "writes": layer_writes(&p) }]));
        assert!(json.get("staleFiles").is_none());
    }

    #[test]
    fn rit_json_hits_print_formatted_json_and_newline() {
        let p = fixture();
        let opts = GrepOptions { in_prefix: Some("src".into()), ..Default::default() };
        let result = grep_index(&p.open(), "TOKEN", &opts).unwrap();
        assert!(result.total_hits > 0);
        let body = grep_result_json(&result);
        let folder = serde_json::to_string(&p.root().to_string_lossy()).unwrap();
        let writes = layer_writes(&p);
        let expected = format!("{},\n  \"indexState\": [\n    {{\n      \"folder\": {folder},\n      \"revision\": null,\n      \"writes\": {writes}\n    }}\n  ],\n  \"staleFiles\": [\n    \"src/app.ts\"\n  ]\n}}\n", body.trim_end_matches('}').trim_end());
        assert_eq!(run(&["TOKEN", "--in", "src", "--json"], p.root()), (0, expected, String::new()));
    }

    #[test]
    fn rit_unknown_scope_is_an_error() {
        let p = fixture();
        assert_eq!(run(&["TOKEN", "--in", "src/nope"], p.root()), (1, String::new(), "✗ nothing indexed under \"src/nope/\" (or any path prefix)\n".into()));
    }

    #[test]
    fn rit_command_passes_pattern_and_multiple_options() {
        let p = fixture();
        let opts = GrepOptions { in_prefix: Some("src".into()), ignore_case: true, ..Default::default() };
        let result = grep_index(&p.open(), "token", &opts).unwrap();
        assert!(result.total_hits > 0);
        assert_eq!(run(&["-i", "--in", "src", "token", "-p", p.root().to_str().unwrap()], p.root()), (0, format!("{}\nStale: src/app.ts\nIndex: no revision write {}\n", format_grep_result(&result), layer_writes(&p)), String::new()));
    }

}

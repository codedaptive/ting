// codechi:test rit
use super::grep_cli_command::answer_stale_grep;

#[test]
fn answer_stale_grep_keeps_guidance_separate_from_errors() {
    use ::cli_support::Answered;
    use ::server_core::protocol::AnswerKind;
    use ::store::{IndexCompletion, LayerId, LayerState, StoreError};
    use ::tool_support::handlers::stale_layer_answer;

    let states = || {
        [("/wt/.ccting/ccting.db", "top", 3), ("/main/.ccting/ccting.db", "base", 7)]
            .into_iter()
            .map(|(path, revision, writes)| LayerState {
                layer: LayerId::new(path),
                recorded_revision: Some(revision.into()),
                writes,
                completion: IndexCompletion::Complete,
                origin: None,
            })
            .collect()
    };
    let stale = || Some(stale_layer_answer(&LayerId::new("/wt/.ccting/ccting.db"), states(), false));
    let guidance = Answered { exit_code: 0, kind: AnswerKind::StaleLayerGuidance };
    let message = "The index layer for /wt is being brought up to date over its base's new revision base, \
                   so it has no answer yet: call again shortly.";
    let text = format!("{message}\n\nIndex: top write 3\nIndex: base write 7\n");
    let json = format!(r#"{{
  "message": "{message}",
  "indexState": [
    {{
      "folder": "/wt",
      "revision": "top",
      "writes": 3
    }},
    {{
      "folder": "/main",
      "revision": "base",
      "writes": 7
    }}
  ]
}}
"#);
    for (name, read, json, expected, stdout, stderr) in [
        ("text", stale(), false, guidance, text.as_str(), ""),
        ("json", stale(), true, guidance, json.as_str(), ""),
        ("missing", None, false, Answered::from(1), "", "✗ no index at missing\n"),
    ] {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let error = StoreError::NoIndex { path: "missing".into() };
        assert_eq!(answer_stale_grep(read, json, &error, &mut out, &mut err), expected, "{name}");
        assert_eq!(out, stdout.as_bytes(), "{name}");
        assert_eq!(err, stderr.as_bytes(), "{name}");
    }
}

mod integration {
    use super::super::grep_cli_command::GrepCliCommand;
    use cli_support::{GlyphChoice, ASCII_GLYPHS};
    use server_core::projects::OpenProjects;
    use server_core::protocol::{CliCommand, CliCommandCall, CliCommandRequest};
    use shared::Language;
    use store::StateRead;
    use std::path::Path;
    use std::sync::Arc;
    use tool_support::project::open_indexed_project;
    use tool_grep::grep::{format::{format_grep_result, grep_result_json, zero_hit_note}, grep_index};
    use tool_support::{project::test_project::TestProject, text_search::GrepOptions};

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
        let answer = GrepCliCommand.answer(&CliCommandCall { status_registry: None, deadline: server_core::deadline::Deadline::unbounded(), not_read_in_time: Vec::new(), request: &request, index_root: root.to_path_buf(), projects, layer_state: None, queue_place: None, index_built: None, rebuild_in_progress: false, fresh_sync: None, savings: None });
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
        let StateRead::Read { states, .. } = opened.read_state(|_| Ok(())).unwrap() else { panic!("unsettled") };
        opened.close().unwrap();
        assert_eq!(states[0].recorded_revision, None);
        states[0].writes
    }

    #[test]
    fn zit_grep_cli_command_reports_waiting_references() {
        let fixture = fixture();
        fixture.leave_unfinished(2);
        let detail = format!("the index's last build or sync did not finish in {}, and a sync is finishing it: 2 references wait for resolution", fixture.root().display());
        let (status, text, _) = run(&["TOKEN"], fixture.root());
        assert_eq!(status, 0);
        let expected = format!("May be missing edges: {detail}");
        assert!(text.lines().any(|line| line == expected), "{text}");
        let (status, out, _) = run(&["TOKEN", "--json"], fixture.root());
        assert_eq!(status, 0);
        let value: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(
            value["completeness"]["reasons"][0]["detail"],
            detail
        );
    }

    #[test]
    fn rit_text_hits_match_formatter_with_scope() {
        let p = fixture();
        let options = GrepOptions { in_prefix: Some("src".into()), ..Default::default() };
        let result = grep_index(&p.open(), "TOKEN", &options).unwrap();
        assert!(result.total_hits > 0);
        assert_eq!(run(&["TOKEN", "--in", "src"], p.root()), (0, format!("{}\nStale: src/app.ts\nIndex: no revision write {}\n", format_grep_result(&result), layer_writes(&p)), String::new()));
    }

    #[test]
    fn rit_fixed_option_reaches_search() {
        let p = fixture();
        let opts = GrepOptions { fixed: true, ..Default::default() };
        let result = grep_index(&p.open(), "remap(verb:", &opts).unwrap();
        assert!(result.total_hits > 0);
        assert_eq!(run(&["remap(verb:", "--fixed"], p.root()), (0, format!("{}\nStale: src/app.ts\nIndex: no revision write {}\n", format_grep_result(&result), layer_writes(&p)), String::new()));
    }

    #[test]
    fn rit_case_insensitive_options_reach_search() {
        let p = fixture();
        let opts = GrepOptions { ignore_case: true, ..Default::default() };
        let result = grep_index(&p.open(), "mixedcase", &opts).unwrap();
        assert!(result.total_hits > 0);
        for flag in ["-i", "--ignore-case"] {
            assert_eq!(run(&["mixedcase", flag], p.root()), (0, format!("{}\nStale: src/app.ts\nIndex: no revision write {}\n", format_grep_result(&result), layer_writes(&p)), String::new()));
        }
    }

    #[test]
    fn rit_zero_hits_print_note_on_stderr() {
        let p = fixture();
        let result = grep_index(&p.open(), "zzzNoSuchThing", &GrepOptions::default()).unwrap();
        assert_eq!(result.total_hits, 0);
        assert_eq!(run(&["zzzNoSuchThing"], p.root()), (0, String::new(), format!("{}\n\nIndex: no revision write {}\n", zero_hit_note(&result), layer_writes(&p))));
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
    fn rit_json_zero_hits_remains_successful() {
        let p = fixture();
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
    fn rit_invalid_pattern_is_an_error() {
        let p = fixture();
        let (code, out, err) = run(&["remap(verb:"], p.root());
        assert_eq!((code, out.as_str()), (1, ""));
        assert!(err.starts_with("✗ invalid pattern \"remap(verb:\": "));
        assert!(err.ends_with('\n'));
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

    #[test]
    fn rit_dash_pattern_after_separator_reaches_search() {
        let p = fixture();
        let opts = GrepOptions { fixed: true, ..Default::default() };
        let result = grep_index(&p.open(), "-dash", &opts).unwrap();
        assert!(result.total_hits > 0);
        assert_eq!(run(&["--fixed", "--", "-dash"], p.root()), (0, format!("{}\nStale: src/app.ts\nIndex: no revision write {}\n", format_grep_result(&result), layer_writes(&p)), String::new()));
    }
}

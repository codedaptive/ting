// codechi:test rit
//! The context command's answer in the server, over a real index opened through a server table.

mod integration {
    use super::super::context_cli_command::ContextCliCommand;
    use ::cli_support::{GlyphChoice, ASCII_GLYPHS};
    use ::index::{index_repo, IndexOptions};
    use ::search::search::corpus::SearchWriter;
    use ::server_core::projects::OpenProjects;
    use ::server_core::protocol::{CliCommand, CliCommandCall, CliCommandRequest};
    use ::shared::test_support::TempDir;
    use ::store::{location::database_path, Store};
    use ::tool_explore::explore::context::{
        build_call_paths_section, build_low_confidence_note, build_task_context,
        find_relevant_context, format_context_as_markdown, BuildContextOptions,
        FindRelevantContextOptions,
    };
    use ::tool_support::project::{open_indexed_project, IndexedProject};
    use serde_json::Value;
    use std::path::Path;
    use std::sync::Arc;

    const TASK: &[&str] = &["parseToken", "expiry", "handling"];

    fn run(args: &[&str], root: &Path) -> (i32, String, String) {
        let request = CliCommandRequest {
            command: "context".into(),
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
        let answer = ContextCliCommand.answer(&CliCommandCall { status_registry: None, deadline: server_core::deadline::Deadline::unbounded(), not_read_in_time: Vec::new(), request: &request, index_root: root.to_path_buf(), projects, layer_state: None, queue_place: None, index_built: None, rebuild_in_progress: false, fresh_sync: None, savings: None });
        (answer.exit_code, answer.stdout, answer.stderr)
    }

    fn indexed(label: &str) -> TempDir {
        indexed_source(label, concat!(
            "export function parseToken(t: string){ return parseTokenExpiry(t) + t.trim().length; }\n",
            "export function parseTokenExpiry(t: string){ return Date.parse(t); }\n",
        ))
    }

    fn indexed_source(label: &str, source: &str) -> TempDir {
        let dir = TempDir::new(label);
        std::fs::create_dir(dir.path.join("src")).unwrap();
        std::fs::write(dir.path.join("src/auth.ts"), source).unwrap();
        let db = database_path(&dir.path);
        let store = Store::open_writer(&db).unwrap();
        let mut sidecar = SearchWriter::open(&db).unwrap();
        let options = IndexOptions { threads: 1, files: Some(&::source_files::DiskFileSource), ..IndexOptions::default() };
        assert!(index_repo(&dir.path, &store, &options, &mut sidecar, &mut |_| {}, None).unwrap().success);
        store.close().unwrap();
        dir
    }

    fn json(args: &[&str], root: &Path) -> Value {
        let (status, out, err) = run(args, root);
        assert_eq!((status, err.as_str()), (0, ""));
        assert!(out.ends_with('\n'));
        serde_json::from_str(&out).unwrap()
    }

    /// The member names of `value`, in order.
    fn keys(value: &Value) -> Vec<&str> {
        value.as_object().unwrap().keys().map(String::as_str).collect()
    }

    #[test]
    fn zit_context_cli_command_reports_waiting_references() {
        let fixture = ::tool_support::project::test_project::TestProject::new(
            "context-waiting", &[("src/auth.ts", ::shared::Language::Typescript, 2)], true,
        );
        fixture.leave_unfinished(2);
        let value = json(&["--format", "json", TASK[0]], fixture.root());
        assert_eq!(value["query"], "parseToken");
        assert_eq!(
            value["completeness"]["reasons"][0]["detail"],
            format!("the index's last build or sync did not finish in {}, and a sync is finishing it: 2 references wait for resolution", fixture.root().display())
        );
    }

    #[test]
    fn rit_json_format_has_query_nodes_and_code_blocks() {
        let dir = indexed("context-json");
        let value = json(&["--format", "json", TASK[0], TASK[1], TASK[2]], &dir.path);
        assert_eq!(value["query"], "parseToken expiry handling");
        assert!(!value["nodes"].as_array().unwrap().is_empty());
        assert!(!value["codeBlocks"].as_array().unwrap().is_empty());
        // SPEC-ting-server rule 53: the state read is the last member; a fixture outside version control
        // records no revision, and its one cold build is write 1.
        assert_eq!(
            keys(&value),
            ["query", "summary", "entryPoints", "nodes", "edges", "codeBlocks", "relatedFiles", "stats", "indexState"]
        );
        let state = &value["indexState"];
        assert_eq!((state[0]["revision"].clone(), state[0]["writes"].clone()), (Value::Null, serde_json::json!(1)));
        assert_eq!(state.as_array().unwrap().len(), 1);
    }

    #[test]
    fn rit_a_named_file_that_differs_on_disk_is_stale() {
        let dir = indexed("context-stale");
        std::fs::write(dir.path.join("src/auth.ts"), "export function changed() {}\n").unwrap();
        let value = json(&["--format", "json", TASK[0], TASK[1], TASK[2]], &dir.path);
        assert_eq!(keys(&value).last().copied(), Some("staleFiles"));
        assert_eq!(value["staleFiles"], serde_json::json!(["src/auth.ts"]));
        let (status, out, err) = run(TASK, &dir.path);
        assert_eq!((status, err.as_str()), (0, ""));
        assert!(out.ends_with("\n\nStale: src/auth.ts\nIndex: no revision write 1\n"), "{out}");
    }

    #[test]
    fn rit_max_nodes_one_bounds_the_symbol_set() {
        let dir = indexed("context-max-one");
        let value = json(&["--format", "json", "--max-nodes", "1", TASK[0], TASK[1], TASK[2]], &dir.path);
        assert_eq!(value["nodes"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn rit_no_code_omits_blocks_but_preserves_nodes() {
        let dir = indexed("context-no-code");
        let value = json(&["--format", "json", "--max-nodes", "8", "--no-code", TASK[0], TASK[1], TASK[2]], &dir.path);
        assert_eq!(value["codeBlocks"], serde_json::json!([]));
        assert!(!value["nodes"].as_array().unwrap().is_empty());
    }

    #[test]
    fn rit_default_format_is_markdown() {
        let dir = indexed("context-markdown");
        let (status, out, err) = run(TASK, &dir.path);
        assert_eq!((status, err.as_str()), (0, ""));
        assert!(out.contains("## Code Context"));
        assert!(out.contains("**Query:** parseToken expiry handling"));
        assert!(out.ends_with('\n'));
    }

    fn expected_markdown(project: &IndexedProject, query: &str) -> (String, bool, bool) {
        let relevant = find_relevant_context(project, query, &FindRelevantContextOptions::default()).unwrap();
        let low = relevant.low_confidence;
        let context = build_task_context(query, relevant.subgraph, &BuildContextOptions::default(),
            &mut |node| Ok(::tool_node::handlers::node::node_code(project, node))).unwrap();
        let paths: Vec<String> = context.entry_points.iter().map(|n| n.file_path.clone())
            .chain(context.subgraph.nodes().iter().map(|n| n.file_path.clone()))
            .chain(context.code_blocks.iter().map(|b| b.file_path.clone())).collect();
        let predicate = project.graph().generated_file_predicate(&paths);
        let call_paths = build_call_paths_section(&context.subgraph);
        let has_call_paths = !call_paths.is_empty();
        let note = if low { build_low_confidence_note(&context.entry_points) } else { String::new() };
        let body = format!("{}{call_paths}{note}", format_context_as_markdown(&context, &*predicate));
        // SPEC-ting-server rule 53: one blank line, then the state read (no revision outside version control,
        // write 1 after the one cold build).
        (format!("{}\n\nIndex: no revision write 1\n", body.trim_end_matches('\n')), low, has_call_paths)
    }

    #[test]
    fn rit_markdown_composes_formatter_and_call_paths_with_final_newline() {
        let dir = indexed_source("context-composition", concat!(
            "export function parseToken(t: string){ return parseTokenExpiry(t) + t.trim().length; }\n",
            "export function parseTokenExpiry(t: string){ return parseExpiryValue(t); }\n",
            "export function parseExpiryValue(t: string){ return Date.parse(t); }\n",
        ));
        let project = IndexedProject::open(&dir.path).unwrap();
        let (expected, _, has_call_paths) = expected_markdown(&project, "parseToken parseTokenExpiry parseExpiryValue");
        assert!(has_call_paths, "fixture must exercise the call-path section");
        assert_eq!(run(&["parseToken", "parseTokenExpiry", "parseExpiryValue"], &dir.path), (0, expected, String::new()));
        project.close().unwrap();
    }

    #[test]
    fn rit_markdown_includes_low_confidence_note_when_retrieval_is_weak() {
        let dir = indexed("context-low-confidence");
        let project = IndexedProject::open(&dir.path).unwrap();
        let (expected, low, _) = expected_markdown(&project, "expiry banana");
        assert!(low, "fixture must produce low-confidence retrieval");
        assert_eq!(run(&["expiry", "banana"], &dir.path), (0, expected, String::new()));
        project.close().unwrap();
    }
}

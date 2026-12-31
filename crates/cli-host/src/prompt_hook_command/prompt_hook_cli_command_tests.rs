// codechi:test rit
//! The prompt hook's answer in the server, over real indexes opened through a server table.

// The fork's hook tests (`frontload-hook.test.ts` :340-470 at `4fdda779`): the server's answer to the command on a
// real index the index lane builds and the tools lane explores, opened through a server table (rit_). The payload is
// shaped as Claude Code sends it.
mod integration {
    use super::super::frontload::{FrontloadProbes, StoreProbes};
    use super::super::prompt_hook_cli_command::PromptHookCliCommand;
    use cli_support::{GlyphChoice, ASCII_GLYPHS};
    use index::{build_project_index, IndexOptions};
    use serde_json::{json, Value};
    use server_core::projects::OpenProjects;
    use server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest};
    use shared::test_support::TempDir;
    use std::cell::Cell;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::time::Duration;
    use store::location::database_path;
    use tool_support::project::open_indexed_project;

    /// The fork's first fixture (:345): one class with one method.
    const ORDERS_AMBIGUOUS: &str = "\nexport class OrderStateMachine {\n  submitOrder() { return true; }\n}\n";
    /// The fork's second fixture (:421): `submitOrder` reaches `transition`.
    const ORDERS_REMINDERS: &str = "\nexport class OrderStateMachine {\n  submitOrder() { return this.transition('submitted'); }\n  transition(state: string) { return state.length > 0; }\n}\n";
    const LINKED: &str = "<system-reminder>\nLinked sessions now (status, not an instruction): trace-order-flow = local_5f0c2a1e-9b7d-4c3a-8e21-3d4f5a6b7c8d (working). To message one, use SendMessage with its id.\n</system-reminder>";
    const WORKSPACE: &str = "<system-reminder>\nThis session runs in a desktop workspace; write temporary files to its scratch folder.\n</system-reminder>";
    const HIGH: &str = "Structural context from Ting";
    const MEDIUM: &str = "Ting found indexed symbols matching this prompt";

    /// A temp folder holding `orders.ts`, indexed as `ccting index` does.
    fn indexed(tag: &str, orders: &str) -> TempDir {
        let tmp = TempDir::new(tag);
        std::fs::write(tmp.join("orders.ts"), orders).unwrap();
        let options = IndexOptions { threads: 1, files: Some(&::source_files::DiskFileSource), ..IndexOptions::default() };
        let built = build_project_index(&tmp.path, &database_path(&tmp.path), &options, Duration::ZERO, &mut |_| {}, None)
            .unwrap();
        assert!(built.success, "{built:?}");
        tmp
    }

    /// The `prompt-hook` request launched in `dir` with `stdin` and `glyphs`.
    fn request(dir: &Path, stdin: String, glyphs: Value) -> CliCommandRequest {
        CliCommandRequest {
            command: "prompt-hook".into(),
            args: vec![],
            launch_dir: dir.to_path_buf(),
            start: dir.to_path_buf(),
            start_is_root: false,
            folder: None,
            glyphs,
            env: Default::default(),
            stdin: Some(stdin),
        }
    }

    fn call(request: &CliCommandRequest) -> CliCommandCall<'_> {
        let projects = Arc::new(OpenProjects::new(Arc::new(open_indexed_project), None));
        CliCommandCall { status_registry: None, deadline: server_core::deadline::Deadline::unbounded(), not_read_in_time: Vec::new(), request, index_root: request.launch_dir.clone(), projects, layer_state: None, queue_place: None, index_built: None, rebuild_in_progress: false, fresh_sync: None, savings: None }
    }

    /// The server's answer to `prompt-hook` launched in `dir` with `stdin` and `glyphs`, from a fresh server table.
    fn answer(dir: &Path, stdin: String, glyphs: Value) -> CliCommandAnswer {
        PromptHookCliCommand::default().answer(&call(&request(dir, stdin, glyphs)))
    }

    /// The real store's probes, counting every probe asked of them.
    struct CountingProbes {
        inner: StoreProbes,
        calls: Cell<usize>,
    }

    impl CountingProbes {
        fn count(&self) {
            self.calls.set(self.calls.get() + 1);
        }
    }

    impl FrontloadProbes for CountingProbes {
        fn is_initialized(&self, dir: &Path) -> bool {
            self.count();
            self.inner.is_initialized(dir)
        }

        fn looks_like_project_root(&self, dir: &Path) -> bool {
            self.count();
            self.inner.looks_like_project_root(dir)
        }

        fn find_indexed_subproject_roots(&self, root: &Path) -> Vec<PathBuf> {
            self.count();
            self.inner.find_indexed_subproject_roots(root)
        }
    }

    /// Claude Code's `UserPromptSubmit` payload for `prompt` sent from `dir`.
    fn payload(dir: &Path, prompt: &str) -> String {
        json!({
            "session_id": "0f1e2d3c-4b5a-6978-8796-a5b4c3d2e1f0",
            "transcript_path": dir.join("transcript.jsonl"),
            "cwd": dir,
            "permission_mode": "default",
            "hook_event_name": "UserPromptSubmit",
            "prompt": prompt,
        })
        .to_string()
    }

    /// The fork's `runPromptHook`: what the hook writes on stdout for `prompt` sent from `dir`; it must exit 0.
    fn hook(dir: &Path, prompt: &str) -> String {
        let answer = answer(dir, payload(dir, prompt), json!(GlyphChoice::of(&ASCII_GLYPHS)));
        assert_eq!(answer.exit_code, 0, "{}", answer.stderr);
        answer.stdout
    }

    fn reminders() -> String {
        format!("{LINKED}\n{WORKSPACE}\n\n")
    }

    #[test]
    fn rit_everyday_portuguese_spanish_and_german_without_indexed_evidence_is_silent() {
        let tmp = indexed("hook-ambiguous-silent", ORDERS_AMBIGUOUS);
        let loud: Vec<&str> = [
            "eu como pizza toda sexta",
            "faz como a gente combinou ontem",
            "roda os testes como esta e me diz o resultado",
            "commita isso como fix, nao como feat",
            "hazlo como ayer",
            "mach es wie gestern",
            "COMO combinado ontem",
            "Wie gestern bitte",
            "como JavaScript?",
            "wie MissingService?",
            "run the tests and report back",
        ]
        .into_iter()
        .filter(|prompt| !hook(&tmp.path, prompt).is_empty())
        .collect();
        assert!(loud.is_empty(), "the hook injected for {loud:?}");
    }

    #[test]
    fn rit_verified_identifiers_or_another_structural_keyword_keep_high() {
        let tmp = indexed("hook-ambiguous-high", ORDERS_AMBIGUOUS);
        let missed: Vec<&str> = [
            "como OrderStateMachine?",
            "como submitOrder()?",
            "wie OrderStateMachine?",
            "como funciona a máquina de estados?",
            "wie funktioniert die Zustandsmaschine?",
            "onde fica a lógica dos pedidos?",
            "¿cómo se procesan los pedidos?",
            "how does OrderStateMachine work?",
        ]
        .into_iter()
        .filter(|prompt| !hook(&tmp.path, prompt).contains(HIGH))
        .collect();
        assert!(missed.is_empty(), "no structural context for {missed:?}");
    }

    #[test]
    fn rit_subagent_hand_back_envelope_naming_indexed_symbols_is_silent() {
        let tmp = indexed("hook-ambiguous-envelope", ORDERS_AMBIGUOUS);
        let report = "how does OrderStateMachine work? submitOrder() calls into the state machine.";
        assert!(hook(&tmp.path, report).contains(HIGH));
        let envelope = format!("<agent-message from=\"agent-7f3e\">\n[Subagent hand-back] {report}\n</agent-message>");
        assert_eq!(hook(&tmp.path, &envelope), "");
    }

    #[test]
    fn rit_indexed_prose_segments_without_keyword_or_token_get_medium() {
        let tmp = indexed("hook-ambiguous-medium", ORDERS_AMBIGUOUS);
        for prompt in ["como state machine?", "wie state machine?"] {
            let output = hook(&tmp.path, prompt);
            assert!(output.contains(MEDIUM), "{prompt}: {output}");
            assert!(output.contains("OrderStateMachine"), "{prompt}: {output}");
            assert!(!output.contains(HIGH), "{prompt}: {output}");
        }
    }

    #[test]
    fn rit_hook_leaves_an_empty_vocab_index_unchanged() {
        let tmp = indexed("hook-empty-vocab", ORDERS_AMBIGUOUS);
        let writer = store::Store::open_writer(&database_path(&tmp.path)).unwrap();
        writer.clear_name_segment_vocab().unwrap();
        let revision = writer.revision().unwrap();
        writer.close().unwrap();

        // The noop-vocab-empty reason is not emitted, so silence is its observable outcome.
        assert_eq!(hook(&tmp.path, "como state machine?"), "", "must not emit {MEDIUM}");

        let reader = store::Store::open_reader(&database_path(&tmp.path)).unwrap();
        assert!(reader.is_name_segment_vocab_empty().unwrap());
        assert_eq!(reader.revision().unwrap(), revision);
    }

    #[test]
    fn rit_short_reply_after_reminders_is_silent() {
        let tmp = indexed("hook-reminders-reply", ORDERS_REMINDERS);
        assert_eq!(hook(&tmp.path, "yes"), "");
        assert_eq!(hook(&tmp.path, &format!("{}yes", reminders())), "");
    }

    #[test]
    fn rit_prompt_of_only_reminders_is_silent() {
        let tmp = indexed("hook-reminders-only", ORDERS_REMINDERS);
        assert_eq!(hook(&tmp.path, &reminders()), "");
        assert_eq!(hook(&tmp.path, &format!(" \n{LINKED}\n\n{WORKSPACE}\n")), "");
    }

    #[test]
    fn rit_explores_what_the_user_typed_not_the_reminders() {
        let tmp = indexed("hook-reminders-explore", ORDERS_REMINDERS);
        let output = hook(&tmp.path, &format!("{}how does submitOrder reach transition?", reminders()));
        assert!(output.contains(HIGH), "{output}");
        assert!(output.contains("**Exploration: how does submitOrder reach transition?**"), "{output}");
        assert!(!output.contains("Linked sessions"), "{output}");
        assert!(!output.contains("trace-order-flow"), "{output}");
    }

    #[test]
    fn rit_prose_naming_indexed_symbols_after_reminders_gets_medium() {
        let tmp = indexed("hook-reminders-medium", ORDERS_REMINDERS);
        let output = hook(&tmp.path, &format!("{LINKED}\n\nstate machine"));
        assert!(output.contains(MEDIUM), "{output}");
        assert!(output.contains("OrderStateMachine"), "{output}");
        assert!(!output.contains(HIGH), "{output}");
    }

    #[test]
    fn rit_envelopes_behind_reminders_are_silent() {
        let tmp = indexed("hook-reminders-envelopes", ORDERS_REMINDERS);
        for (label, envelope) in [
            ("a message from another session", "<cross-session-message from=\"local_9a8b7c6d-1e2f-4a3b-9c8d-7e6f5a4b3c2d\" name=\"trace-order-flow\">\nI traced how OrderStateMachine.submitOrder() reaches transition(). Ready for review.\n</cross-session-message>"),
            ("a task notification", "<task-notification>\n<task-id>b7d3k2</task-id>\n<status>completed</status>\n<summary>Background command \"trace submitOrder flow\" completed (exit code 0)</summary>\n</task-notification>"),
            ("a subagent hand-back", "<agent-message from=\"agent-7f3e\">\n[Subagent hand-back] submitOrder() calls transition() on OrderStateMachine.\n</agent-message>"),
        ] {
            assert_eq!(hook(&tmp.path, &format!("{LINKED}\n\n{envelope}")), "", "{label} behind the linked reminder");
            assert_eq!(hook(&tmp.path, &format!("{}{envelope}", reminders())), "", "{label} behind both reminders");
        }
    }

    #[test]
    fn rit_message_from_another_session_on_its_own_is_silent() {
        let tmp = indexed("hook-reminders-cross-session", ORDERS_REMINDERS);
        assert_eq!(hook(&tmp.path, "<cross-session-message from=\"local_9a8b7c6d-1e2f-4a3b-9c8d-7e6f5a4b3c2d\" name=\"trace-order-flow\">\nhow does OrderStateMachine work?\n</cross-session-message>"), "");
    }

    #[test]
    fn rit_own_index_root_is_the_indexed_dir_for_a_structural_prompt_and_none_when_gated_out() {
        let tmp = indexed("hook-own-root", ORDERS_AMBIGUOUS);
        for (case, prompt, expected) in [
            ("structural prompt", "how does OrderStateMachine work?", Some(tmp.path.clone())),
            ("gated-out prompt", "yes", None),
        ] {
            let request = request(&tmp.path, payload(&tmp.path, prompt), json!(GlyphChoice::of(&ASCII_GLYPHS)));
            assert_eq!(PromptHookCliCommand::default().own_index_root(&request, &call(&request).projects), expected, "{case}");
        }
    }

    #[test]
    fn rit_own_index_root_probes_the_requests_folder() {
        let (custom, default) = (TempDir::new("hook-own-custom"), TempDir::new("hook-own-default"));
        for (dir, folder) in [(&custom, Some(".custom")), (&default, None)] {
            let db = store::location::database_path_in(&dir.path, folder);
            std::fs::create_dir_all(db.parent().unwrap()).unwrap();
            drop(store::Store::open_writer(&db).unwrap());
        }
        let rows = [
            ("custom index, custom folder", &custom.path, Some(".custom"), Some(custom.path.clone())),
            ("custom index, unset folder", &custom.path, None, None),
            ("default index, unset folder", &default.path, None, Some(default.path.clone())),
            ("default index, custom folder", &default.path, Some(".custom"), None),
        ];
        for (case, dir, folder, expected) in rows {
            let stdin = payload(dir, "how does OrderStateMachine work?");
            let request = CliCommandRequest {
                folder: folder.map(String::from),
                ..request(dir, stdin, json!(GlyphChoice::of(&ASCII_GLYPHS)))
            };
            assert_eq!(PromptHookCliCommand::default().own_index_root(&request, &call(&request).projects), expected, "{case}");
        }
    }

    #[test]
    fn rit_answer_reuses_the_plan_own_index_root_made_for_the_same_request_once() {
        let tmp = indexed("hook-plan-once", ORDERS_AMBIGUOUS);
        let glyphs = json!(GlyphChoice::of(&ASCII_GLYPHS));
        let first = request(&tmp.path, payload(&tmp.path, "how does OrderStateMachine work?"), glyphs.clone());
        let other = request(&tmp.path, payload(&tmp.path, "how does submitOrder work?"), glyphs);
        let probes = CountingProbes {
            inner: StoreProbes {
                home: None,
                folder: None,
                built: Arc::new(|d, f| ::store::location::is_initialized_in(d, f)),
            },
            calls: Cell::new(0),
        };

        let command = PromptHookCliCommand::default();
        assert_eq!(command.own_index_root_with(&first, &probes), Some(tmp.path.clone()));
        let planned = probes.calls.get();
        assert!(planned > 0, "own_index_root probed nothing");
        let served = command.answer_with(&call(&first), &probes);
        assert_eq!(probes.calls.get(), planned, "answer planned the same request again");
        assert_eq!(served, PromptHookCliCommand::default().answer(&call(&first)));
        assert!(served.stdout.contains(HIGH), "{}", served.stdout);

        let command = PromptHookCliCommand::default();
        command.own_index_root_with(&first, &probes);
        for (case, request) in [("another prompt", &other), ("the same request once the plan was taken", &first)] {
            let before = probes.calls.get();
            command.answer_with(&call(request), &probes);
            assert!(probes.calls.get() > before, "{case}: answer planned nothing");
        }
    }

    #[test]
    fn rit_glyphs_that_are_not_a_glyph_choice_answer_nothing_with_exit_0() {
        let tmp = indexed("hook-bad-glyphs", ORDERS_AMBIGUOUS);
        assert!(hook(&tmp.path, "how does OrderStateMachine work?").contains(HIGH));
        let answer = answer(&tmp.path, payload(&tmp.path, "how does OrderStateMachine work?"), json!("unicode"));
        assert_eq!(answer, CliCommandAnswer { stdout: String::new(), stderr: String::new(), exit_code: 0, ..Default::default() });
    }
}

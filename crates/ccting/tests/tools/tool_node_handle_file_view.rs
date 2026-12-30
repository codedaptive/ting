// codechi:test rit
use ::shared::EdgeKind;
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
#[cfg(unix)]
use ::shared::PROGRAM_NAME;
use ::tool_support::handlers::test_graph::edge;
use ::tool_support::handlers::test_graph::source_project;
use ::tool_support::handlers::test_graph::symbol;
use ::tool_support::project::test_project::file_record;
use ::tool_support::project::test_project::TestProject;

use ::tool_node::handlers::node::handle_file_view;

// Every test reads a TestProject written to disk: integration.
mod integration {
    use super::*;

    const MOD: &str = "pub mod a;\npub mod b;\npub fn dispatch() {\n    a::run();\n}\n";

    fn project(label: &str) -> TestProject {
        let nodes = [
            symbol("f", NodeKind::File, "mod.rs", "src/commands/mod.rs", 0),
            Node {
                signature: Some("() -> ()".into()),
                ..symbol(
                    "d",
                    NodeKind::Function,
                    "dispatch",
                    "src/commands/mod.rs",
                    3,
                )
            },
            symbol("m", NodeKind::Function, "main", "src/main.rs", 1),
        ];
        let edges = [edge("m", "d", EdgeKind::Calls)];
        source_project(
            label,
            &[
                ("src/commands/mod.rs", MOD),
                ("src/main.rs", "fn main() {}\n"),
            ],
            &nodes,
            &edges,
        )
    }

    fn view(
        project: &TestProject,
        file: &str,
        offset: Option<f64>,
        limit: Option<usize>,
        symbols: bool,
    ) -> String {
        let result = handle_file_view(&project.open(), file, offset, limit, symbols);
        assert!(!result.is_error, "{}", result.content[0].text);
        result.content[0].text.clone()
    }

    #[test]
    fn rit_the_whole_file_is_numbered_like_read_under_its_blast_radius() {
        let project = project("view-whole");
        assert_eq!(
            view(&project, "commands/mod.rs", None, None, false),
            "**src/commands/mod.rs** — 6 lines, 1 symbol · used by 1 file: src/main.rs\n\n\
             1\tpub mod a;\n2\tpub mod b;\n3\tpub fn dispatch() {\n4\t    a::run();\n5\t}\n6\t\n\nIndex: no revision write 1"
        );
    }

    #[test]
    fn rit_a_window_says_its_range_and_a_line_suffix_sets_it() {
        // The query of golden node/commands-mod-lines.txt (`node -f <file> --offset 20 --limit 40`), in small.
        let project = project("view-window");
        let expected = "**src/commands/mod.rs** — 6 lines, 1 symbol · used by 1 file: src/main.rs\n\n\
             3\tpub fn dispatch() {\n4\t    a::run();\n\n\
             (lines 3–4 of 6 — pass `offset`/`limit` for another range, or `node <symbol>` for one symbol in full)\n\nIndex: no revision write 1";
        assert_eq!(
            view(&project, "src/commands/mod.rs", Some(3.0), Some(2), false),
            expected
        );
        assert_eq!(
            view(&project, "src/commands/mod.rs:3-4", None, None, false),
            expected
        );
        let past = view(&project, "src/commands/mod.rs", Some(9.0), None, false);
        assert_eq!(past, "**src/commands/mod.rs** has 6 lines — offset 9 is past the end. used by 1 file: src/main.rs\n\nIndex: no revision write 1");
    }

    #[test]
    fn rit_symbols_only_is_the_symbol_map() {
        // The query of golden node/commands-mod-symbols.txt (`node -f <file> --symbols-only`).
        let project = project("view-symbols");
        assert_eq!(
            view(&project, "mod.rs", None, None, true),
            "**src/commands/mod.rs** — 1 symbol, used by 1 file: src/main.rs\n\n**Symbols**\n\
             - `dispatch` (function) () -> () — :3\n\n> Drop `symbolsOnly` (or pass `offset`/`limit`) to read the source, like Read.\n\nIndex: no revision write 1"
        );
    }

    #[test]
    fn rit_several_or_no_matching_files_and_a_config_file_have_their_answers() {
        let project = project("view-misses");
        assert_eq!(
            view(&project, ".rs", None, None, false),
            "\".rs\" matches 2 indexed files — pass a longer path:\n\n- src/commands/mod.rs\n- src/main.rs\n\nIndex: no revision write 1"
        );
        assert!(view(&project, "nope.ts", None, None, false)
            .starts_with("No indexed file matches \"nope.ts\". "));
        let config = FileRecord {
            language: Language::Yaml,
            ..file_record("app.yaml", Language::Yaml, 1)
        };
        let key = Node {
            language: Language::Yaml,
            ..symbol("k", NodeKind::Constant, "db.password", "app.yaml", 2)
        };
        let yaml = TestProject::with_rows("view-config", &[key], &[], &[config], false);
        std::fs::write(yaml.root().join("app.yaml"), "db:\n  password: hunter2\n").unwrap();
        let text = view(&yaml, "app.yaml", None, None, false);
        assert!(!text.contains("hunter2"), "{text}");
        assert!(text.starts_with("**app.yaml** — configuration/data file, no other indexed file depends on it\n\n**Keys (values withheld for safety)**\n- `db.password` (constant) — :2"), "{text}");
    }

    #[cfg(unix)]
    #[test]
    fn rit_an_unreadable_file_gives_its_symbols_and_an_empty_index_says_to_index() {
        let project = project("view-gone");
        std::fs::remove_file(project.root().join("src/commands/mod.rs")).unwrap();
        std::os::unix::fs::symlink(project.root().join("absent"), project.root().join("src/commands/mod.rs")).unwrap();
        let text = view(&project, "src/commands/mod.rs", None, None, false);
        assert!(text.starts_with("**src/commands/mod.rs** — could not read from disk (it may have moved since indexing). used by 1 file"), "{text}");
        assert!(
            text.ends_with("\n\n> Read `src/commands/mod.rs` directly for its current content.\n\nIndex: no revision write 1"),
            "{text}"
        );
        let empty = TestProject::with_rows("view-empty", &[], &[], &[], false);
        assert_eq!(
            view(&empty, "a.rs", None, None, false),
            format!("No files indexed. Run `{PROGRAM_NAME} index` first.\n\nIndex: no revision write 1")
        );
    }

    /// A test file on disk (`tests/x.test.ts`) with one function and no dependents.
    fn test_file_project(label: &str) -> TestProject {
        let check = symbol("t", NodeKind::Function, "checks", "tests/x.test.ts", 2);
        source_project(
            label,
            &[("tests/x.test.ts", "// t\nit('checks', () => {});\n")],
            &[check],
            &[],
        )
    }

    #[test]
    fn rit_a_test_file_symbol_map_header_carries_the_test_file_label() {
        let project = test_file_project("view-test-symbols");
        let text = view(&project, "tests/x.test.ts", None, None, true);
        assert_eq!(
            text.lines().next(),
            Some("**tests/x.test.ts** · test file — 1 symbol, no other indexed file depends on it"),
            "{text}"
        );
    }

    #[test]
    fn rit_a_test_config_file_header_carries_the_test_file_label() {
        let config = file_record("tests/fixtures/app.yaml", Language::Yaml, 1);
        let key = Node {
            language: Language::Yaml,
            ..symbol("k", NodeKind::Constant, "db.host", "tests/fixtures/app.yaml", 1)
        };
        let yaml = TestProject::with_rows("view-test-config", &[key], &[], &[config], false);
        std::fs::create_dir_all(yaml.root().join("tests/fixtures")).unwrap();
        std::fs::write(yaml.root().join("tests/fixtures/app.yaml"), "db:\n  host: x\n").unwrap();
        let text = view(&yaml, "tests/fixtures/app.yaml", None, None, false);
        assert!(
            text.starts_with("**tests/fixtures/app.yaml** · test file — configuration/data file, no other indexed file depends on it\n\n"),
            "{text}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn rit_an_unreadable_test_file_header_carries_the_test_file_label() {
        let project = test_file_project("view-test-gone");
        std::fs::remove_file(project.root().join("tests/x.test.ts")).unwrap();
        std::os::unix::fs::symlink(project.root().join("absent"), project.root().join("tests/x.test.ts")).unwrap();
        let text = view(&project, "tests/x.test.ts", None, None, false);
        assert!(
            text.starts_with("**tests/x.test.ts** · test file — could not read from disk (it may have moved since indexing). no other indexed file depends on it\n\n"),
            "{text}"
        );
    }
}

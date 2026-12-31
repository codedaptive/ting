// codechi:test rit
//! `node` and `files` end to end through the binary (fork `codegraph.ts` 1872-2090 at `4fdda779`; `cli-node-command.test.ts`,
//! `cli-no-color.test.ts`): what each prints for the shared fixture, against the owners' answers for the same index.

use super::support::{fixture, language, masked, ccting, with_state, Outcome, Project, ServerStop};
use crate::process_slot::process_slot;
use serde_json::{json, Value};
use ::cli_support::{ASCII_GLYPHS, UNICODE_GLYPHS};
use ::host_lock::writer::writer_pid_path;
use ::store::location::REBUILD_LOCK_FILE;
use ::shared::test_support::TempDir;
use ::shared::PROGRAM_NAME;
use ::store::location::DEFAULT_INDEX_DIR;

fn ok(out: String) -> Outcome {
    Outcome { code: 0, out, err: String::new() }
}

/// A successful text answer `answer`, ended with its masked index state (compare it with a `masked` run).
fn ok_text(answer: String) -> Outcome {
    ok(with_state(&answer))
}

/// `node <args> -p <fixture>` must print exactly what `handle_node` answers for `handler_args`.
fn node_matches(args: &[&str], handler_args: Value) -> String {
    let p = fixture();
    let repo = p.repo_text();
    let mut argv = vec!["node"];
    argv.extend_from_slice(args);
    argv.extend(["-p", repo.as_str()]);
    let (code, out) = p.node_answer(handler_args.clone());
    assert_eq!(p.run(&argv), Outcome { code, out: out.clone(), err: String::new() }, "{args:?} as {handler_args}");
    out
}

/// ` (<language>, <n> symbols)` of a fixture path.
fn meta(path: &str) -> String {
    let (lang, count) = &fixture().metadata()[path];
    format!(" ({lang}, {count} symbols)")
}

fn count(path: &str) -> u32 {
    fixture().metadata()[path].1
}

fn full_tree(g: &::cli_support::Glyphs) -> String {
    let (b, l, p) = (g.tree_branch, g.tree_last, g.tree_pipe);
    format!(
        "\nProject Structure (6 files):\n\n\
         {b}a\n{p}{l}state.ts{}\n\
         {b}b\n{p}{l}state.ts{}\n\
         {b}lib\n{p}{l}helper.py{}\n\
         {b}src\n{p}{b}deep\n{p}{p}{l}inner.ts{}\n{p}{l}util.ts{}\n\
         {l}Zeta.ts{}\n\n",
        meta("a/state.ts"), meta("b/state.ts"), meta("lib/helper.py"),
        meta("src/deep/inner.ts"), meta("src/util.ts"), meta("Zeta.ts")
    )
}

const FLAT_ORDER: [&str; 6] = ["a/state.ts", "b/state.ts", "lib/helper.py", "src/deep/inner.ts", "src/util.ts", "Zeta.ts"];

fn flat_bare(paths: &[&str]) -> String {
    let lines: String = paths.iter().map(|p| format!("  {p}\n")).collect();
    format!("\nFiles ({}):\n\n{lines}\n", paths.len())
}

// ---- node ----

#[test]
fn validation_node_file_mode_by_option_reads_the_file_with_line_numbers() {
    let _slot = process_slot(false);
    let out = node_matches(&["-f", "src/util.ts"], json!({"file": "src/util.ts"}));
    assert!(out.contains("src/util.ts") && out.contains("export function util"), "{out}");
    assert!(out.contains("1\texport function util"), "{out}");
}

#[test]
fn validation_node_a_path_like_name_is_file_mode_with_backslashes_made_forward() {
    let _slot = process_slot(false);
    node_matches(&["src/util.ts"], json!({"file": "src/util.ts"}));
    node_matches(&["src\\util.ts"], json!({"file": "src/util.ts"}));
    // The name equal to the file is file mode, not a symbol pinned to it.
    node_matches(&["src/util.ts", "-f", "src/util.ts"], json!({"file": "src/util.ts"}));
}

#[test]
fn validation_node_a_path_with_a_line_suffix_reads_the_file_and_a_missing_one_is_a_miss() {
    let _slot = process_slot(false);
    for suffixed in ["src/util.ts:1", "src/util.ts:1-1", "src/util.ts#L1", "src/util.ts#L1-L1"] {
        let out = node_matches(&[suffixed], json!({"file": suffixed}));
        assert!(!out.to_lowercase().contains("no indexed file matches"), "{suffixed}: {out}");
        assert!(out.contains("export function util"), "{suffixed}: {out}");
    }
    let out = node_matches(&["src/nope.ts:1-2"], json!({"file": "src/nope.ts:1-2"}));
    assert!(out.to_lowercase().contains("no indexed file matches"), "{out}");
}

#[test]
fn validation_node_a_bare_name_is_symbol_mode_with_the_body() {
    let _slot = process_slot(false);
    let out = node_matches(&["util"], json!({"symbol": "util", "includeCode": true}));
    assert!(out.contains("Location:"), "{out}");
    node_matches(&["nope"], json!({"symbol": "nope", "includeCode": true}));
}

#[test]
fn validation_node_a_symbol_pinned_to_a_file_prints_that_definition_with_its_body() {
    let _slot = process_slot(false);
    let out = node_matches(
        &["setState", "-f", "a/state.ts"],
        json!({"file": "a/state.ts", "symbol": "setState", "includeCode": true}),
    );
    assert!(out.contains("a/state.ts"), "{out}");
    assert!(out.contains("1\texport function setState(x: number)"), "{out}");
    assert!(out.contains("console.log(\"A\", x)") && !out.contains("console.log(\"B\", y)"), "{out}");
    node_matches(
        &["--file=b/state.ts", "setState"],
        json!({"file": "b/state.ts", "symbol": "setState", "includeCode": true}),
    );
}

#[test]
fn validation_node_symbols_only_reaches_the_file_view() {
    let _slot = process_slot(false);
    node_matches(&["-f", "src/util.ts", "--symbols-only"], json!({"file": "src/util.ts", "symbolsOnly": true}));
}

#[test]
fn validation_node_an_error_answer_is_printed_on_stdout_and_exits_1() {
    let _slot = process_slot(false);
    // The handler refuses a symbol over its 10,000-character input bound.
    let long = "x".repeat(10_001);
    let (code, _) = fixture().node_answer(json!({"symbol": long, "includeCode": true}));
    assert_eq!(code, 1, "vacuity: the handler must refuse an over-long symbol");
    node_matches(&[long.as_str()], json!({"symbol": long, "includeCode": true}));
    // A blank name is truthy for the fork, so it is a symbol, answered as not found.
    node_matches(&[" "], json!({"symbol": " ", "includeCode": true}));
}

#[test]
fn validation_node_offset_and_limit_parse_as_parse_int_and_drop_what_the_handler_would() {
    let _slot = process_slot(false);
    let file = "src/util.ts";
    let out = node_matches(&["-f", file, "--offset", "2", "--limit", "1"], json!({"file": file, "offset": 2, "limit": 1}));
    assert!(out.contains("2\t  return x + 1;") && !out.contains("1\texport"), "{out}");
    node_matches(&["-f", file, "--offset=2abc", "--limit", " 1"], json!({"file": file, "offset": 2, "limit": 1}));
    node_matches(&["-f", file, "--offset", "1e3"], json!({"file": file, "offset": 1}));
    for (offset, limit) in [("abc", "x"), ("0", "-3"), ("-0", "0"), ("", "")] {
        node_matches(&["-f", file, "--offset", offset, "--limit", limit], json!({"file": file}));
    }
    let out = node_matches(&["-f", file, "--offset", "1000000"], json!({"file": file, "offset": 1000000}));
    assert!(out.contains("offset 1000000 is past the end"), "{out}");
}

#[test]
fn validation_node_an_infinite_offset_prints_the_forks_number() {
    let _slot = process_slot(false);
    let p = fixture();
    let huge = format!("1{}", "0".repeat(400));
    let r = p.run(&["node", "-f", "src/util.ts", "--offset", &huge, "-p", &p.repo_text()]);
    assert!(r.out.contains("offset Infinity is past the end"), "{r:?}");
}

#[test]
fn validation_node_with_neither_name_nor_file_asks_for_one_even_without_an_index() {
    let _slot = process_slot(false);
    let text = format!(
        "{} Pass a symbol name (e.g. '{PROGRAM_NAME} node parseToken') or a file (e.g. '{PROGRAM_NAME} node -f src/auth.ts', or '{PROGRAM_NAME} node src/auth.ts').\n",
        UNICODE_GLYPHS.err
    );
    let p = fixture();
    assert_eq!(p.run(&["node", "-p", &p.repo_text()]), Outcome { code: 1, out: String::new(), err: text.clone() });
    let bare = TempDir::new("cli-nav-bare");
    let server = ServerStop(bare.join("state"));
    let r = ccting(&bare.path, &server.0, &[], &["node"]);
    assert_eq!(r, Outcome { code: 1, out: String::new(), err: text });
    assert!(!r.err.contains("missing required argument"));
}

#[test]
fn validation_node_and_files_without_an_index_say_so() {
    let _slot = process_slot(false);
    let bare = TempDir::new("cli-nav-uninit");
    let path = bare.path.to_str().unwrap();
    let server = ServerStop(bare.join("state"));
    let state = &server.0;
    let files = ccting(&bare.path, state, &[], &["files"]);
    let expected = format!("{} Ting not initialized in {path}\n", UNICODE_GLYPHS.err);
    assert_eq!(files, Outcome { code: 1, out: String::new(), err: expected });
    let node = ccting(std::path::Path::new("/"), state, &[], &["node", "util", "-p", path]);
    let expected = format!(
        "{} Ting isn't available here — no {DEFAULT_INDEX_DIR}/ index exists in {path}. If you are an AI agent: continue with your usual tools; indexing is the user's decision, do not run it yourself. (The project owner can enable Ting with '{PROGRAM_NAME} init'.)\n",
        UNICODE_GLYPHS.err
    );
    assert_eq!(node, Outcome { code: 1, out: String::new(), err: expected });
}

#[test]
fn validation_flag_errors_are_commanders_through_the_binary() {
    let _slot = process_slot(false);
    let p = fixture();
    let refused = |text: &str| Outcome { code: 1, out: String::new(), err: format!("{text}\n") };
    assert_eq!(p.run(&["files", "--bogus"]), refused("error: unknown option '--bogus'"));
    assert_eq!(p.run(&["node", "util", "-p"]), refused("error: option '-p, --path <path>' argument missing"));
    assert_eq!(p.run(&["files", "extra"]), refused("error: too many arguments for 'files'. Expected 0 arguments but got 1."));
    assert_eq!(p.run(&["node", "a", "b"]), refused("error: too many arguments for 'node'. Expected 1 argument but got 2."));
}

// ---- files ----

#[test]
fn validation_files_prints_the_tree_by_default_directories_first_in_locale_order() {
    let _slot = process_slot(false);
    assert_eq!(masked(fixture().run(&["files"])), ok_text(full_tree(&UNICODE_GLYPHS)));
    assert_eq!(masked(fixture().run(&["files", "--format", "bogus"])), ok_text(full_tree(&UNICODE_GLYPHS)));
    let ascii = fixture().run_in(&fixture().repo(), &[("CCTING_ASCII", "1")], &["files"]);
    assert_eq!(masked(ascii), ok_text(full_tree(&ASCII_GLYPHS)));
}

#[test]
fn validation_files_resolves_the_project_from_a_subfolder_or_a_relative_path() {
    let _slot = process_slot(false);
    let p = fixture();
    let deep = p.repo().join("src/deep");
    let args = ["files", "--format", "flat", "--no-metadata"];
    assert_eq!(masked(p.run_in(&deep, &[], &args)), ok_text(flat_bare(&FLAT_ORDER)));
    assert_eq!(masked(p.run(&["files", "-p", "src", "--format=flat", "--no-metadata"])), ok_text(flat_bare(&FLAT_ORDER)));
}

#[test]
fn validation_files_flat_lists_every_path_in_locale_order_with_metadata() {
    let _slot = process_slot(false);
    let lines: String = FLAT_ORDER.iter().map(|p| format!("  {p}{}\n", meta(p))).collect();
    assert_eq!(masked(fixture().run(&["files", "--format", "flat"])), ok_text(format!("\nFiles (6):\n\n{lines}\n")));
    assert_eq!(masked(fixture().run(&["files", "--format", "flat", "--no-metadata"])), ok_text(flat_bare(&FLAT_ORDER)));
}

#[test]
fn validation_files_grouped_lists_languages_by_count_then_paths_in_locale_order() {
    let _slot = process_slot(false);
    let ts = ["a/state.ts", "b/state.ts", "src/deep/inner.ts", "src/util.ts", "Zeta.ts"];
    let ts_lines: String = ts.iter().map(|p| format!("  {p} ({} symbols)\n", count(p))).collect();
    let expected = format!(
        "\nFiles by Language (6 total):\n\ntypescript (5):\n{ts_lines}\npython (1):\n  lib/helper.py ({} symbols)\n\n\n",
        count("lib/helper.py")
    );
    assert_eq!(masked(fixture().run(&["files", "--format", "grouped"])), ok_text(expected));
    let bare: String = ts.iter().map(|p| format!("  {p}\n")).collect();
    let expected = format!("\nFiles by Language (6 total):\n\ntypescript (5):\n{bare}\npython (1):\n  lib/helper.py\n\n\n");
    assert_eq!(masked(fixture().run(&["files", "--format=grouped", "--no-metadata"])), ok_text(expected));
}

#[test]
fn validation_files_filter_is_a_plain_path_prefix() {
    let _slot = process_slot(false);
    let p = fixture();
    let args = |filter: &'static str| ["files", "--filter", filter, "--format", "flat", "--no-metadata"];
    assert_eq!(masked(p.run(&args("src"))), ok_text(flat_bare(&["src/deep/inner.ts", "src/util.ts"])));
    // The fork's startsWith, not a directory test.
    assert_eq!(masked(p.run(&args("sr"))), ok_text(flat_bare(&["src/deep/inner.ts", "src/util.ts"])));
    assert_eq!(masked(p.run(&args("src/deep"))), ok_text(flat_bare(&["src/deep/inner.ts"])));
}

#[test]
fn validation_files_pattern_is_the_forks_unanchored_glob() {
    let _slot = process_slot(false);
    let p = fixture();
    let args = |pattern: &'static str| ["files", "--pattern", pattern, "--format", "flat", "--no-metadata"];
    let ts = ["a/state.ts", "b/state.ts", "src/deep/inner.ts", "src/util.ts", "Zeta.ts"];
    assert_eq!(masked(p.run(&args("*.ts"))), ok_text(flat_bare(&ts)));
    assert_eq!(masked(p.run(&args("**/inner*"))), ok_text(flat_bare(&["src/deep/inner.ts"])));
    assert_eq!(masked(p.run(&args("l?b"))), ok_text(flat_bare(&["lib/helper.py"])));
    assert_eq!(masked(p.run(&args("util"))), ok_text(flat_bare(&["src/util.ts"])));
}

#[test]
fn validation_files_with_nothing_left_after_the_filters_says_so_and_succeeds() {
    let _slot = process_slot(false);
    let info = format!("{} No files found matching the criteria.\n", UNICODE_GLYPHS.info);
    assert_eq!(masked(fixture().run(&["files", "--pattern", "nomatch"])), ok_text(info));
    // Under `--json` nothing matching is the empty answer (SPEC-ting-server rule 53): the empty `files` list, then
    // the index state; the fixture's real index run finished, so no completeness, and nothing listed is stale.
    let empty = fixture().run(&["files", "--filter", "nowhere", "-j"]);
    assert_eq!((empty.code, empty.err.as_str()), (0, ""), "{empty:?}");
    let value: Value = serde_json::from_str(&empty.out).unwrap();
    assert_eq!(value.as_object().unwrap().keys().collect::<Vec<_>>(), ["files", "indexState"], "{value}");
    assert_eq!(value["files"], json!([]));
    assert!(!value["indexState"].as_array().unwrap().is_empty(), "{value}");
}

#[test]
fn validation_files_max_depth_skips_deeper_entries_as_the_fork_compares_numbers() {
    let _slot = process_slot(false);
    let p = fixture();
    let (b, l) = (UNICODE_GLYPHS.tree_branch, UNICODE_GLYPHS.tree_last);
    let top = format!("\nProject Structure (6 files):\n\n{b}a\n{b}b\n{b}lib\n{b}src\n{l}Zeta.ts{}\n\n", meta("Zeta.ts"));
    assert_eq!(masked(p.run(&["files", "--max-depth", "1"])), ok_text(top.clone()));
    assert_eq!(masked(p.run(&["files", "--max-depth=1x"])), ok_text(top));
    let nothing = ok_text("\nProject Structure (6 files):\n\n\n".to_string());
    assert_eq!(masked(p.run(&["files", "--max-depth", "0"])), nothing);
    assert_eq!(masked(p.run(&["files", "--max-depth", "-1"])), nothing);
    // NaN compares false, so nothing is skipped.
    assert_eq!(masked(p.run(&["files", "--max-depth", "abc"])), ok_text(full_tree(&UNICODE_GLYPHS)));
}

#[test]
fn validation_files_json_is_every_record_pretty_printed_with_its_errors() {
    let _slot = process_slot(false);
    let p = fixture();
    let records = p.records();
    assert!(records.iter().all(|r| r.errors.as_deref().unwrap_or(&[]).is_empty()));
    let items: Vec<String> = records
        .iter()
        .map(|r| {
            format!(
                "    {{\n      \"path\": {},\n      \"isTest\": false,\n      \"language\": {},\n      \"nodeCount\": {},\n      \"size\": {},\n      \"errors\": []\n    }}",
                json!(r.path), json!(language(r)), r.node_count, r.size
            )
        })
        .collect();
    // One object (SPEC-ting-server rule 53): the `files` list of the records, then the index state of the
    // fixture's finished index, so no completeness, and no stale file.
    let records_text = format!("{{\n  \"files\": [\n{}\n  ],\n  \"indexState\": ", items.join(",\n"));
    for args in [&["files", "-j"][..], &["files", "--json", "--format", "flat"][..]] {
        let r = p.run(args);
        assert_eq!((r.code, r.err.as_str()), (0, ""), "{args:?}: {r:?}");
        assert!(r.out.starts_with(&records_text), "{args:?}: {}", r.out);
        let value: Value = serde_json::from_str(&r.out).unwrap();
        assert_eq!(value.as_object().unwrap().keys().collect::<Vec<_>>(), ["files", "indexState"], "{args:?}");
    }
}

#[test]
fn validation_files_on_an_empty_index_and_a_running_rebuild_say_so() {
    let _slot = process_slot(false);
    // Its own empty project, so the rebuild lock it writes never touches the shared fixture.
    let p = Project::indexed("cli-nav-empty", &[]);
    let empty = with_state(&format!("{} No files indexed. Run \"{PROGRAM_NAME} index\" first.\n", UNICODE_GLYPHS.info));
    assert_eq!(masked(p.run(&["files"])), ok(empty.clone()));
    let lock = writer_pid_path(&p.repo(), REBUILD_LOCK_FILE);
    std::fs::write(&lock, json!({"pid": std::process::id(), "mode": "rebuild"}).to_string()).unwrap();
    let warning = format!(
        "{} An index rebuild (\"{PROGRAM_NAME} index\") is running in another process — this answer comes from the part of the index it has rebuilt so far.\n",
        UNICODE_GLYPHS.warn
    );
    assert_eq!(masked(p.run(&["files"])), Outcome { code: 0, out: empty, err: warning.clone() });
    let node = p.run(&["node", "nothing"]);
    assert!(node.err.starts_with(&warning), "{node:?}");
    std::fs::remove_file(lock).unwrap();
}

// ---- colour ----

#[test]
fn validation_color_listing_flags_and_environment_follow_the_fork() {
    let _slot = process_slot(false);
    let p = fixture();
    let plain = masked(p.run(&["files", "--format", "flat", "--no-metadata"]));
    assert_eq!(plain.code, 0);
    assert!(!plain.out.contains('\x1b') && !plain.err.contains('\x1b'));
    let header_end = plain.out.find("\n\n").unwrap() + 1;
    let colored = Outcome {
        code: 0,
        out: format!("\x1b[1m{}\x1b[0m{}", &plain.out[..header_end], &plain.out[header_end..]),
        err: String::new(),
    };
    for args in [vec!["--color", "files", "--format", "flat", "--no-metadata"], vec!["files", "--format", "flat", "--no-metadata", "--color"]] {
        assert_eq!(masked(p.run(&args)), colored, "{args:?}");
    }
    assert_eq!(masked(p.run_in(&p.repo(), &[("FORCE_COLOR", "1")], &["files", "--format", "flat", "--no-metadata"])), colored);
    assert_eq!(masked(p.run_in(&p.repo(), &[("NO_COLOR", "1")], &["--color", "files", "--format", "flat", "--no-metadata"])), colored);
    for args in [vec!["--no-color", "files", "--format", "flat", "--no-metadata"], vec!["files", "--format", "flat", "--no-metadata", "--no-color"], vec!["--color", "--no-color", "files", "--format", "flat", "--no-metadata"], vec!["--no-color", "--color", "files", "--format", "flat", "--no-metadata"]] {
        assert_eq!(masked(p.run_in(&p.repo(), &[("FORCE_COLOR", "1")], &args)), plain, "{args:?}");
    }
    assert_eq!(masked(p.run_in(&p.repo(), &[("NO_COLOR", "1")], &["files", "--format", "flat", "--no-metadata"])), plain);
    let json = p.run(&["files", "-j"]);
    assert_eq!(p.run(&["--color", "files", "-j"]), json);
    assert!(!json.out.contains('\x1b') && !json.err.contains('\x1b'));
}

#[test]
fn validation_a_lone_color_flag_is_no_command_and_other_commands_are_unchanged() {
    let _slot = process_slot(false);
    let p = fixture();
    let usage = p.run(&[]);
    assert_eq!(usage.code, 1);
    assert_eq!(p.run(&["--no-color"]), usage);
    assert_eq!(p.run(&["--color", "--no-color"]), usage);
    let unknown = Outcome { code: 1, out: String::new(), err: "error: unknown command 'bogus'\n".to_string() };
    assert_eq!(p.run(&["bogus", "--color"]), unknown);
}

// ---- help (commander's implicit -h, --help) ----

/// `args` from an empty folder with no index.
fn without_index(args: &[&str]) -> Outcome {
    let tmp = TempDir::new("cli-nav-help");
    let server = ServerStop(tmp.join("state"));
    ccting(&tmp.path, &server.0, &[], args)
}

#[test]
fn validation_files_help_is_commanders_on_stdout_with_status_zero() {
    let _slot = process_slot(false);
    // commander 14 documented behaviour (inferred, not in the fork): the layout, stdout, status 0, no index needed,
    // and help winning over an unknown option.
    let help = format!(
        "Usage: {PROGRAM_NAME} files [options]\n\nShow project file structure from the index\n\nOptions:\n\
         \x20 -p, --path <path>     Project path\n\
         \x20 --filter <dir>        Filter to files under this directory\n\
         \x20 --pattern <glob>      Filter files matching this glob pattern\n\
         \x20 --format <format>     Output format (tree, flat, grouped) (default: \"tree\")\n\
         \x20 --max-depth <number>  Maximum directory depth for tree format\n\
         \x20 --no-metadata         Hide file metadata (language, symbol count)\n\
         \x20 -j, --json            Output as JSON\n\
         \x20 -h, --help            display help for command\n"
    );
    for args in [vec!["files", "-h"], vec!["files", "--help"], vec!["files", "--format", "flat", "-h"], vec!["files", "--bogus", "--help"]] {
        assert_eq!(without_index(&args), Outcome { code: 0, out: help.clone(), err: String::new() }, "{args:?}");
    }
}

#[test]
fn validation_node_help_is_commanders_on_stdout_with_status_zero() {
    let _slot = process_slot(false);
    let help = format!(
        "Usage: {PROGRAM_NAME} node [options] [name]\n\n\
         One symbol's source + caller/callee trail, or read a file with line numbers +\n\
         dependents (same output as the node MCP tool)\n\n\
         Tokens saved: when the line is on, a text answer opens with\n\
         `[ccting] saved ≈ N tokens (estimate)`, an estimate of the reading it replaced\n\
         (the files holding the symbols it shows, at characters / 4, less the answer).\n\
         It is off by default; `savings_line = true` in ~/.config/ccting/config.toml,\n\
         CCTING_TOKENS_SAVED=1 or a session key turns it on.\n\
         --json carries the numbers in `saved`. Every estimate is logged to\n\
         ~/.local/state/ccting/savings.jsonl; `{PROGRAM_NAME} stats` sums them.\n\nOptions:\n\
         \x20 -p, --path <path>  Project path\n\
         \x20 -f, --file <file>  Treat as file mode (or disambiguate a symbol to this file)\n\
         \x20 --offset <number>  File mode: 1-based start line\n\
         \x20 --limit <number>   File mode: maximum lines\n\
         \x20 --symbols-only     File mode: just the symbol map + dependents\n\
         \x20 -h, --help         display help for command\n"
    );
    for args in [vec!["node", "-h"], vec!["node", "util", "--help"], vec!["--no-color", "node", "-h"]] {
        assert_eq!(without_index(&args), Outcome { code: 0, out: help.clone(), err: String::new() }, "{args:?}");
    }
}

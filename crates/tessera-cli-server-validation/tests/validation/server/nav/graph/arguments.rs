use super::*;

pub(super) fn validation_each_command_needs_its_symbol_and_an_index() {
    let tmp = TempDir::new("cli-nav-graph-uninit");
    let _guard = crate::process::State::new(&tmp.join("state"));
    let path = tmp.path.to_str().unwrap();
    for command in COMMANDS {
        let missing = ccting(&tmp.path, &tmp.join("state"), &[], &[command, "-p", path]);
        let refused = Outcome { code: 1, out: String::new(), err: "error: missing required argument 'symbol'\n".into() };
        assert_eq!(missing, refused, "{command}");
        let uninit = ccting(&tmp.path, &tmp.join("state"), &[], &[command, "x", "-p", path]);
        let refused = Outcome { code: 1, out: String::new(), err: format!("{} Ting not initialized in {path}\n", G.err) };
        assert_eq!(uninit, refused, "{command}");
    }
}

// ---- commander's short-option forms (crates/cli-nav/src/nav_commands/support/parse_nav_args_tests.rs has the rules) ----

/// `args` as given, from `repo/`: exit 0, nothing on stderr, the parsed JSON answer.
fn json_argv(args: &[&str]) -> Value {
    let r = small().run(args);
    assert_eq!((r.code, r.err.as_str()), (0, ""), "{args:?}: {r:?}");
    fork_json(args[0], serde_json::from_str(&r.out).unwrap_or_else(|e| panic!("{args:?}: {e}: {}", r.out)))
}

pub(super) fn validation_a_short_value_flag_takes_the_rest_of_its_token() {
    let repo = small().repo_text();
    let attached_path = format!("-p{repo}");
    let out = json_argv(&["callees", "source", "-j", "-l2", attached_path.as_str()]);
    assert_eq!((&out["limit"], &out["truncated"]), (&json!(2), &json!(true)));
    assert_eq!(names(&out["callees"]), callee_names(2));
    let impact = json_argv(&["impact", "f0", "-j", "-d3"]);
    assert_eq!((&impact["depth"], &impact["nodeCount"]), (&json!(3), &json!(4)));
}

pub(super) fn validation_boolean_short_flags_combine_with_a_value_flag_last() {
    for args in [vec!["callees", "source", "-jl", "2"], vec!["callees", "source", "-jl2"]] {
        let out = json_argv(&args);
        assert_eq!((&out["limit"], &out["truncated"]), (&json!(2), &json!(true)), "{args:?}");
    }
    let impact = json_argv(&["impact", "f0", "-jd", "1"]);
    assert_eq!((&impact["depth"], &impact["nodeCount"]), (&json!(1), &json!(2)));
    let refused = small().run(&["callees", "source", "-jx"]);
    assert_eq!(refused, Outcome { code: 1, out: String::new(), err: "error: unknown option '-x'\n".into() });
}

pub(super) fn validation_a_negative_number_is_the_symbol_not_an_option() {
    let r = small().run(&["callers", "-5"]);
    assert_eq!((r.code, r.err.as_str()), (0, ""), "{r:?}");
    let out = fork_text("callers", &r.out);
    assert!(out.starts_with(&format!("{} Symbol \"-5\" not found", G.info)), "{out}");
}

// ---- help (commander's implicit -h, --help) ----

/// The callers/callees help: their declarations differ only in the description.
fn connections_help(command: &str, description: &str) -> String {
    format!(
        "Usage: {PROGRAM_NAME} {command} [options] <symbol>\n\n{description}\n\nOptions:\n\
         \x20 -p, --path <path>     Project path\n\
         \x20 -f, --file <path>     Narrow definitions by file path or suffix (no match:\n\
         \x20                       show all with a note)\n\
         \x20 -l, --limit <number>  Maximum results per definition (also caps the JSON\n\
         \x20                       union) (default: \"20\")\n\
         \x20 -j, --json            Output as JSON\n\
         \x20 -h, --help            display help for command\n"
    )
}

pub(super) fn validation_graph_help_is_commanders_on_stdout_with_status_zero_and_no_symbol_or_index_needed() {
    // commander 14 documented behaviour (inferred, not in the fork): the layout (padding, default, wrapping at 80
    // columns), stdout, status 0, and help winning over a missing symbol, an unknown option and extra arguments.
    let tmp = TempDir::new("cli-nav-graph-help");
    let _guard = crate::process::State::new(&tmp.join("state"));
    let impact = format!(
        "Usage: {PROGRAM_NAME} impact [options] <symbol>\n\nAnalyze what code is affected by changing a symbol\n\n\
         Edge confidence is a ranking of how the edge was bound, not a probability.\n\nOptions:\n\
         \x20 -p, --path <path>     Project path\n\
         \x20 -f, --file <path>     Narrow definitions by file path or suffix (no match:\n\
         \x20                       show all with a note)\n\
         \x20 -d, --depth <number>  Traversal depth (default: \"2\")\n\
         \x20 -j, --json            Output as JSON\n\
         \x20 -h, --help            display help for command\n"
    );
    for (command, help) in [
        ("callers", connections_help("callers", "Find all functions/methods that call a specific symbol")),
        ("callees", connections_help("callees", "Find all functions/methods called by a specific symbol")),
        ("impact", impact),
    ] {
        for args in [vec![command, "-h"], vec![command, "--help"], vec![command, "x", "-jh"], vec![command, "a", "b", "--bogus", "-h"]] {
            let got = ccting(&tmp.path, &tmp.join("state"), &[], &args);
            assert_eq!(got, Outcome { code: 0, out: help.clone(), err: String::new() }, "{args:?}");
        }
    }
}

pub(super) fn validation_help_after_a_double_dash_or_as_a_value_is_not_help() {
    // commander 14 documented behaviour (inferred, not in the fork).
    // `-l -h`: the limit is "-h", parseInt NaN, so the answer lists nothing under its count.
    let r = small().run(&["callers", "-l", "-h", "beta"]);
    let nan_limit = "\nCallers of \"beta\" (1):\n\nfunction beta (typescript) — color.ts:2\n";
    assert_eq!(r, answered("callers", nan_limit, &r));
    let r = small().run(&["callers", "beta", "--", "-h"]);
    assert_eq!(r, Outcome { code: 1, out: String::new(), err: "error: too many arguments for 'callers'. Expected 1 argument but got 2.\n".into() });
}

// codechi:test zut
use std::collections::BTreeSet;
use crate::done::served::command_words;

const HELP: &str = r#"//! The help.
const OPTIONS: [(&str, &str); 2] = [
    ("-V, --version", "output the version number"),
    ("-h, --help", "display help for command"),
];
/// The commands ("quoted (words)" here are no terms).
const COMMANDS: [(&str, &str); 4] = [
    (
        "init [options] [path]",
        "Initialize (in a project) the index",
    ),
    ("daemon|daemons [options]", "Show the server (one per machine)"),
    ("version", "Print the version (also: -v, --version)"),
    ("help [command]", "display help for command"),
];
const LATER: [&str; 1] = ["after"];
"#;

const ROUTE: &str = r#"//! "a" => in a comment
fn dispatch(command: &str) -> i32 {
    if command == "worktree-hook" {
        return run("in-body");
    }
    match command {
        // "commented" => no word
        "botlink" => botlink("arg" => 1),
        "init" | "uninit" => maintain(command),
        "-v" | "--version" => { eprintln!("not \"me\""); 0 }
        Err(e) => fail("after arrow"),
        _ => 1,
    }
}
"#;

#[test]
fn zut_command_words() {
    let set = |words: &[&str]| words.iter().map(|word| word.to_string()).collect::<BTreeSet<_>>();
    for (case, help, routes, want) in [
        ("help terms only", HELP, vec![], set(&["daemon", "daemons", "help", "init", "version"])),
        ("route arms and command ==", "", vec![ROUTE], set(&["--version", "-v", "botlink", "init", "uninit", "worktree-hook"])),
        ("help and two routes", HELP, vec![ROUTE, "    \"status\" => status,\n"],
            set(&["--version", "-v", "botlink", "daemon", "daemons", "help", "init", "status", "uninit", "version", "worktree-hook"])),
        ("no COMMANDS block", "const OPTIONS: [(&str, &str); 1] = [(\"-h\", \"help\")];\n", vec![], set(&[])),
    ] {
        assert_eq!(command_words(help, &routes), want, "{case}");
    }
}

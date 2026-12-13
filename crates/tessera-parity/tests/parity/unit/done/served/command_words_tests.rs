use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::done::served::{command_words, read_commands};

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

/// commands.tsv names every word the product dispatches, and only those, each at a site whose line holds it.
fn commands_tsv_names_every_dispatched_word() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = manifest.join("../..");
    let read = |path: &Path| fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let tsv = manifest.join("tests/parity/done/served/commands.tsv");
    let rows = read_commands(&read(&tsv)).unwrap_or_else(|e| panic!("{}: {e}", tsv.display()));
    let help = read(&root.join("crates/cli-support-help/src/program_help.rs"));
    let routes = [
        "cli-dispatch/src/run.rs",
        "cli-routes/src/cwd_route.rs",
        "cli-routes/src/stdin_route.rs",
        "cli-routes/src/help_route.rs",
    ].map(|file| read(&root.join("crates").join(file)));
    let dispatched = command_words(&help, &routes.each_ref().map(String::as_str));
    let listed: BTreeSet<String> = rows.iter().map(|row| row.word.clone()).collect();
    assert!(
        listed == dispatched,
        "dispatched but not in commands.tsv: {:?}; in commands.tsv but not dispatched: {:?}",
        dispatched.difference(&listed).collect::<Vec<_>>(),
        listed.difference(&dispatched).collect::<Vec<_>>()
    );
    for row in &rows {
        let (path, line) = row.site.rsplit_once(':').unwrap_or_else(|| panic!("{}: site {}", row.id, row.site));
        let number: usize = line.parse().unwrap_or_else(|e| panic!("{}: site {}: {e}", row.id, row.site));
        let text = read(&root.join(path));
        let held = text.lines().nth(number - 1).unwrap_or_default();
        assert!(held.contains(&format!("\"{}\"", row.word)), "{}: {} does not hold \"{}\": {held}", row.id, row.site, row.word);
    }
}

case_table! {
    zut_command_words,
    commands_tsv_names_every_dispatched_word,
}

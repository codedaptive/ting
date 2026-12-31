// codechi:test rit
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::done::served::{command_words, read_commands};

/// commands.tsv names every word the product dispatches, and only those, each at a site whose line holds it.
#[test]
fn commands_tsv_names_every_dispatched_word() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = manifest.join("../..");
    let read = |path: &Path| fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let tsv = manifest.join("tests/parity/done/served/commands.tsv");
    let rows = read_commands(&read(&tsv)).unwrap_or_else(|e| panic!("{}: {e}", tsv.display()));
    let help = read(&root.join("crates/cli-support/src/program_help.rs"));
    let routes: Vec<String> = ["run.rs", "cwd_route.rs", "stdin_route.rs", "help_route.rs"]
        .iter()
        .map(|file| read(&root.join("crates/cli/src").join(file)))
        .collect();
    let dispatched = command_words(&help, &routes.iter().map(String::as_str).collect::<Vec<_>>());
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

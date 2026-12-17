use cli_support_help::{command_help_row, program_help, wrap_words};

#[test]
fn program_help_expands_aliases_and_hides_internal_commands() {
    let help = program_help();
    assert!(help.starts_with(&format!("Usage: {} [options] [command]\n\n", shared::PROGRAM_NAME)));
    assert!(help.contains("\nOptions:\n") && help.contains("\nCommands:\n"));
    assert!(!help.contains("{program}"));
    assert!(help.ends_with('\n') && !help.ends_with("\n\n"));
    let (term, description) = command_help_row("refactor-candidates").unwrap();
    assert!(help.contains(term) && description.contains("duplicates"));
    assert!(help.contains(command_help_row("stats").unwrap().0));
    let daemon = command_help_row("daemon").unwrap();
    assert_eq!(command_help_row("daemons").unwrap(), daemon);
    assert!(help.contains(daemon.0));
    for hidden in ["serve", "prompt-hook", "unknown", ""] {
        assert_eq!(command_help_row(hidden), None);
        assert!(!help.lines().any(|l| l.split_whitespace().next() == Some(hidden)));
    }
}

#[test]
fn wrapping_counts_characters_and_never_splits_a_word() {
    assert_eq!(wrap_words("", 4), [""]);
    assert_eq!(wrap_words("é é abc", 3), ["é é", "abc"]);
    assert_eq!(wrap_words("é é abc", 2), ["é", "é", "abc"]);
    assert_eq!(wrap_words("one two", 0), ["one", "two"]);
}

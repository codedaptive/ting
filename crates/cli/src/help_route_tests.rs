// codechi:test zit
//! The help words and what each asks for.

use super::help_route::help_route;
use super::help_route_type::HelpRoute;

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|word| word.to_string()).collect()
}

#[test]
fn zut_help_flags_and_bare_help_ask_for_the_program_help() {
    for word in ["--help", "-h", "help"] {
        assert_eq!(help_route(word, &[]), Some(HelpRoute::Program), "{word}");
    }
    // Commander reads the flags as the program's own options, so what follows them does not change the answer.
    assert_eq!(help_route("--help", &words(&["node"])), Some(HelpRoute::Program));
}

#[test]
fn zut_help_with_a_command_asks_for_that_commands_help() {
    let args = words(&["node", "extra"]);
    assert_eq!(help_route("help", &args), Some(HelpRoute::Command("node")));
    let args = words(&["bogus"]);
    assert_eq!(help_route("help", &args), Some(HelpRoute::Command("bogus")));
}

#[test]
fn zut_other_words_are_not_help_words() {
    for word in ["node", "--version", "helps", "-H", "--h"] {
        assert_eq!(help_route(word, &words(&["--help"])), None, "{word}");
    }
}

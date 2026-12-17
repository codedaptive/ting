// codechi:test zit
//! The context command's `--format` and `--max-nodes` validation.

use super::context_options::context_options;
use crate::nav_commands::support::NavArgs;

fn options(pairs: &[(&str, &str)]) -> NavArgs {
    NavArgs {
        options: pairs.iter().map(|(key, value)| ((*key).to_string(), (*value).to_string())).collect(),
        positionals: vec!["task".to_string()],
    }
}

#[test]
fn zut_defaults_are_markdown_and_no_limit() {
    assert_eq!(context_options(&options(&[])), Ok((false, None)));
}

#[test]
fn zut_json_and_markdown_are_the_accepted_formats() {
    assert_eq!(context_options(&options(&[("--format", "json")])), Ok((true, None)));
    assert_eq!(context_options(&options(&[("--format", "markdown")])), Ok((false, None)));
}

#[test]
fn zut_unknown_format_is_rejected() {
    assert_eq!(context_options(&options(&[("--format", "yaml")])),
        Err("Unknown format \"yaml\" — use \"markdown\" or \"json\".".to_string()));
}

#[test]
fn zut_max_nodes_reads_a_decimal_prefix() {
    assert_eq!(context_options(&options(&[("--max-nodes", "3abc")])), Ok((false, Some(3))));
    assert_eq!(context_options(&options(&[("--max-nodes", "1")])), Ok((false, Some(1))));
}

#[test]
fn zut_max_nodes_below_one_or_unreadable_is_rejected() {
    for value in ["0", "-2", "NaN", ""] {
        assert_eq!(context_options(&options(&[("--max-nodes", value)])),
            Err(format!("--max-nodes expects a positive integer, got \"{value}\".")), "{value}");
    }
}

#[test]
fn zut_format_is_checked_before_max_nodes() {
    assert_eq!(context_options(&options(&[("--format", "yaml"), ("--max-nodes", "no")])),
        Err("Unknown format \"yaml\" — use \"markdown\" or \"json\".".to_string()));
}

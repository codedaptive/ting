// codechi:test zut
//! `config_warning` formats the fork's default `logWarn` output with its single context argument.
//! A supported message placeholder consumes the context; otherwise it is appended using Node-style inspect.

use std::path::Path;

use super::config_warning::config_warning;

#[test]
fn malformed_json_has_the_message_then_the_file_and_error_context_as_node_inspects_it() {
    let warning = config_warning(
        Path::new("/project/ccting.json"), "Ignoring ccting.json: not valid JSON", Some("bad")
    );
    assert_eq!(
        warning,
        "[Ting] Ignoring ccting.json: not valid JSON { file: '/project/ccting.json', error: 'bad' }"
    );
}

#[test]
fn validation_diagnostics_keep_the_message_verbatim_and_only_add_file_context() {
    let message = "Ignoring a \"deprioritize\" entry in ccting.json: every pattern must be a non-empty string";
    assert_eq!(config_warning(Path::new("root/ccting.json"), message, None), format!(
        "[Ting] {message} {{ file: 'root/ccting.json' }}"
    ));
}

#[test]
fn a_path_with_an_apostrophe_is_inspected_in_double_quotes() {
    assert_eq!(
        config_warning(Path::new("root/it's/ccting.json"), "Message", None),
        "[Ting] Message { file: \"root/it's/ccting.json\" }"
    );
}

#[test]
fn a_path_with_a_double_quote_is_inspected_in_single_quotes() {
    assert_eq!(
        config_warning(Path::new("root/\"x\"/ccting.json"), "Message", None),
        "[Ting] Message { file: 'root/\"x\"/ccting.json' }"
    );
}

#[test]
fn a_backslash_in_the_path_is_inspected_as_a_doubled_backslash() {
    assert_eq!(
        config_warning(Path::new("root\\x/ccting.json"), "Message", None),
        "[Ting] Message { file: 'root\\\\x/ccting.json' }"
    );
}

#[test]
fn a_newline_in_the_path_is_inspected_as_backslash_n() {
    assert_eq!(
        config_warning(Path::new("root/a\nb/ccting.json"), "Message", None),
        "[Ting] Message { file: 'root/a\\nb/ccting.json' }"
    );
}

#[test]
fn an_apostrophe_in_the_error_context_is_inspected_in_double_quotes() {
    assert_eq!(
        config_warning(Path::new("/project/ccting.json"), "Message", Some("it's bad")),
        "[Ting] Message { file: '/project/ccting.json', error: \"it's bad\" }"
    );
}

#[test]
fn the_single_context_argument_is_consumed_by_the_first_supported_format_specifier() {
    for specifier in ["%s", "%o", "%O"] {
        assert_eq!(config_warning(Path::new("p"), &format!("{specifier} %s %% %d"), None),
            "[Ting] { file: 'p' } %s % %d");
    }
    for specifier in ["%d", "%i", "%f"] {
        assert_eq!(config_warning(Path::new("p"), specifier, None), "[Ting] NaN");
    }
    assert_eq!(config_warning(Path::new("p"), "%c %o", None), "[Ting]  %o");
    assert_eq!(config_warning(Path::new("p"), "%j", Some("a\nb")),
        "[Ting] {\"file\":\"p\",\"error\":\"a\\nb\"}");
}

#[test]
fn literal_percent_and_unknown_formats_do_not_consume_the_context() {
    assert_eq!(config_warning(Path::new("p"), "%% %q %", None),
        "[Ting] % %q % { file: 'p' }");
}

#[test]
fn long_contexts_wrap_independently_of_message_length() {
    assert_eq!(config_warning(Path::new(&"p".repeat(60)), "Message", Some("bad")),
        format!("[Ting] Message {{\n  file: '{}',\n  error: 'bad'\n}}", "p".repeat(60)));
    assert_eq!(config_warning(Path::new("p"), &"m".repeat(100), None),
        format!("[Ting] {} {{ file: 'p' }}", "m".repeat(100)));
}

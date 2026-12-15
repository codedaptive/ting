# cli-botlink-args

- The botlink executable adds the command exactly once: tests/cases/botlink_argv_tests.rs::the_botlink_executable_adds_the_command_exactly_once
- Any other name leaves the arguments alone: tests/cases/botlink_argv_tests.rs::any_other_name_leaves_the_arguments_alone
- Http is taken from anywhere after the verb with or without a url: tests/cases/http_arguments.rs::http_is_taken_from_anywhere_after_the_verb_with_or_without_a_url
- A non local http url or http with socket is refused: tests/cases/http_arguments.rs::a_non_local_http_url_or_http_with_socket_is_refused
- Usage errors are reported: tests/cases/http_arguments.rs::usage_errors_are_reported
- Only a plain http url of this machines loopback is accepted: tests/cases/local_http_url_parse_tests.rs::only_a_plain_http_url_of_this_machines_loopback_is_accepted
- An absolute path or a unix url names a local socket: tests/cases/local_socket_address_tests.rs::an_absolute_path_or_a_unix_url_names_a_local_socket
- The servers pipe name is accepted unchanged: tests/cases/local_socket_address_tests.rs::the_servers_pipe_name_is_accepted_unchanged
- A network address or a relative path is refused: tests/cases/local_socket_address_tests.rs::a_network_address_or_a_relative_path_is_refused
- Executable hints use program name in botlink usage errors: tests/cases/parse_bot_args_tests.rs::executable_hints_use_program_name_in_botlink_usage_errors
- The four verbs parse: tests/cases/parse_bot_args_tests.rs::the_four_verbs_parse
- Socket is taken from anywhere after the verb: tests/cases/parse_bot_args_tests.rs::socket_is_taken_from_anywhere_after_the_verb
- An optional JSON base and separator precede argument pairs: tests/cases/parse_call_arguments_tests.rs::an_optional_json_base_and_separator_precede_argument_pairs
- Key value pairs overlay the base and decode integers and booleans only: tests/cases/parse_call_arguments_tests.rs::key_value_pairs_overlay_the_base_and_decode_integers_and_booleans_only
- Arguments that are not one JSON object are refused: tests/cases/parse_call_arguments_tests.rs::arguments_that_are_not_one_json_object_are_refused

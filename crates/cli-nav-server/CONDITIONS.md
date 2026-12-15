# cli-nav-server

- The server opens the index in the requests folder → tests/cases/nav_cli_command_tests.rs::zit_the_server_opens_the_index_in_the_requests_folder
- files passes the request folder to the opener and reports its failure on stderr with status 1 → tests/project_handle.rs::unavailable_folder_reports_the_opener_error
- The server renders cycles with the requested ASCII or Unicode glyphs: tests/cases/nav_cli_command_tests.rs::zit_the_server_answers_from_the_index_root_and_says_what_stopped_it
- The server reports an unknown option before opening a project: tests/cases/nav_cli_command_tests.rs::zit_the_server_answers_from_the_index_root_and_says_what_stopped_it
- The server prints an open failure for an absent cycles project and returns 1: tests/cases/nav_cli_command_tests.rs::zit_the_server_answers_from_the_index_root_and_says_what_stopped_it
- The server rejects an invalid glyph choice with status 1: tests/cases/nav_cli_command_tests.rs::zit_the_server_answers_from_the_index_root_and_says_what_stopped_it
- The server emits the file list first in JSON: tests/cases/nav_cli_command_tests.rs::zit_the_server_answers_from_the_index_root_and_says_what_stopped_it
- The node handler clears a pending graph error before the next callers request: tests/cases/nav_cli_command_tests.rs::zit_qwmqmrxu_node_does_not_leave_a_graph_error_for_callers

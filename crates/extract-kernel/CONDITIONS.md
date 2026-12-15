# extract-kernel

## extract_file
- Protobuf descriptor accessors are methods where invoked → tests/contracts/cpp_methods.rs::protobuf_descriptor_accessors_are_methods_where_invoked
- Only C++ files get them after the extracted nodes → tests/contracts/cpp_methods.rs::only_cpp_files_get_them_after_the_extracted_nodes
- Recovery samples reach the walker as deferrals → tests/contracts/deferred.rs::recovery_samples_reach_the_walker_as_deferrals
- A caller-supplied TypeScript language overrides the header extension and preserves the input path → tests/contracts/extensions.rs::supplied_text_and_language_win_over_the_extension
- Every kernel language dispatches and decodes its file node → tests/contracts/extract_file.rs::every_kernel_language_dispatches_and_decodes_its_file_node
- A language the kernel does not handle is unsupported → tests/contracts/extract_file.rs::a_language_the_kernel_does_not_handle_is_unsupported
- A parse error is a defer → tests/contracts/extract_file.rs::a_parse_error_is_a_defer
- Nesting deeper than the stack allows is a defer not a crash → tests/contracts/extract_file.rs::nesting_deeper_than_the_stack_allows_is_a_defer_not_a_crash
- Every kernel language matches its golden → tests/contracts/parity.rs::every_kernel_language_matches_its_golden
- Torture files extract with CRLF line endings → tests/contracts/parity.rs::torture_files_extract_with_crlf_line_endings
- A broken c file still defers → tests/contracts/parity.rs::a_broken_c_file_still_defers
- The block of an else a do a case and a statement expression parses without an error → tests/contracts/statement_contexts.rs::the_block_of_an_else_a_do_a_case_and_a_statement_expression_parses_without_an_error
- The body of a control statement parses without an error → tests/contracts/statement_contexts.rs::the_body_of_a_control_statement_parses_without_an_error
- Where no statement can stand parses without an error → tests/contracts/statement_contexts.rs::where_no_statement_can_stand_parses_without_an_error
- A statement macro before a block has a reference from its enclosing function → tests/contracts/statement_references.rs::is_still_used_by_a_function_that_writes_it_before_a_block
- A statement macro followed by another statement retains its reference without a semicolon → tests/contracts/statement_references.rs::is_still_used_when_the_next_statement_stands_where_its_semicolon_would_be
- Consecutive statement macros without semicolons each retain a reference → tests/contracts/statement_references.rs::is_still_used_in_a_run_of_them_each_without_its_semicolon
- Multiline, labelled and nested statements preserve their macro references → tests/contracts/statement_references.rs::is_still_used_over_lines_after_a_label_and_in_a_nested_block

## extract_file_within
- A language outside the kernel is refused before any budget → tests/contracts/extract_file_within.rs::a_language_outside_the_kernel_is_refused_before_any_budget
- Parse budget timeout returns fork timeout result → tests/contracts/parse_budget_timeout.rs::parse_budget_timeout_returns_fork_timeout_result

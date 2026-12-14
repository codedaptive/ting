# extract-kernel

## cpp methods
- Protobuf descriptor accessors are methods where invoked → tests/contracts/cpp_methods.rs::protobuf_descriptor_accessors_are_methods_where_invoked
- Only cpp files get them after the extracted nodes → tests/contracts/cpp_methods.rs::only_cpp_files_get_them_after_the_extracted_nodes

## extensions
- A mapped custom extension is scanned detected and extracted → tests/contracts/extensions.rs::a_mapped_custom_extension_is_scanned_detected_and_extracted
- Erlang is detected and its files are source files → tests/contracts/extensions.rs::erlang_is_detected_and_its_files_are_source_files
- Solidity is a source file → tests/contracts/extensions.rs::solidity_is_a_source_file
- A user mapping takes precedence over a built in extension → tests/contracts/extensions.rs::a_user_mapping_takes_precedence_over_a_built_in_extension

## extract file
- Every kernel language dispatches and decodes its file node → tests/contracts/extract_file.rs::every_kernel_language_dispatches_and_decodes_its_file_node
- A language the kernel does not handle is unsupported → tests/contracts/extract_file.rs::a_language_the_kernel_does_not_handle_is_unsupported
- A parse error is a defer → tests/contracts/extract_file.rs::a_parse_error_is_a_defer
- Nesting deeper than the stack allows is a defer not a crash → tests/contracts/extract_file.rs::nesting_deeper_than_the_stack_allows_is_a_defer_not_a_crash

## extract file within
- A language outside the kernel is refused before any budget → tests/contracts/extract_file_within.rs::a_language_outside_the_kernel_is_refused_before_any_budget

## parity
- Every kernel language matches its golden → tests/contracts/parity.rs::every_kernel_language_matches_its_golden
- Torture files extract with crlf line endings → tests/contracts/parity.rs::torture_files_extract_with_crlf_line_endings
- A broken c file still defers → tests/contracts/parity.rs::a_broken_c_file_still_defers

## parse budget timeout
- Parse budget timeout returns fork timeout result → tests/contracts/parse_budget_timeout.rs::parse_budget_timeout_returns_fork_timeout_result

## statement contexts
- The block of an else a do a case and a statement expression parses without an error → tests/contracts/statement_contexts.rs::the_block_of_an_else_a_do_a_case_and_a_statement_expression_parses_without_an_error
- The body of a control statement parses without an error → tests/contracts/statement_contexts.rs::the_body_of_a_control_statement_parses_without_an_error
- Where no statement can stand parses without an error → tests/contracts/statement_contexts.rs::where_no_statement_can_stand_parses_without_an_error

## statement references
- A statement macro is still used by a function that writes it before a block → tests/contracts/statement_references.rs::is_still_used_by_a_function_that_writes_it_before_a_block
- A statement macro is still used when the next statement stands where its semicolon would be → tests/contracts/statement_references.rs::is_still_used_when_the_next_statement_stands_where_its_semicolon_would_be
- A statement macro is still used in a run of them each without its semicolon → tests/contracts/statement_references.rs::is_still_used_in_a_run_of_them_each_without_its_semicolon
- A statement macro is still used over lines after a label and in a nested block → tests/contracts/statement_references.rs::is_still_used_over_lines_after_a_label_and_in_a_nested_block

## tree sitter timed
- Every node has the same timestamp within the call → tests/contracts/tree_sitter_timed.rs::zit_every_node_has_the_same_timestamp_within_the_call
- Duration is set by the wrapper → tests/contracts/tree_sitter_timed.rs::zit_duration_is_set_by_the_wrapper
- Value refs environment controls file constant reads → tests/contracts/tree_sitter_timed.rs::zit_value_refs_environment_controls_file_constant_reads
- Set token returns cancelled → tests/contracts/tree_sitter_timed.rs::zit_set_token_returns_cancelled

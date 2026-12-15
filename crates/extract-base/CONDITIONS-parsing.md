# Kernel parsing, preprocessing and component scripts

## extract_file
- Protobuf descriptor accessors are methods where invoked → tests/kernel_parse/cpp_methods.rs::protobuf_descriptor_accessors_are_methods_where_invoked
- Only C++ files get them after the extracted nodes → tests/kernel_parse/cpp_methods.rs::only_cpp_files_get_them_after_the_extracted_nodes
- Recovery samples reach the walker as deferrals → tests/kernel_parse/deferred.rs::recovery_samples_reach_the_walker_as_deferrals
- A caller-supplied TypeScript language overrides the header extension and preserves the input path → tests/kernel_parse/extensions.rs::supplied_text_and_language_win_over_the_extension
- Every kernel language dispatches and decodes its file node → tests/kernel_parse/extract_file.rs::every_kernel_language_dispatches_and_decodes_its_file_node
- A language the kernel does not handle is unsupported → tests/kernel_parse/extract_file.rs::a_language_the_kernel_does_not_handle_is_unsupported
- A parse error is a defer → tests/kernel_parse/extract_file.rs::a_parse_error_is_a_defer
- Nesting deeper than the stack allows is a defer not a crash → tests/kernel_parse/extract_file.rs::nesting_deeper_than_the_stack_allows_is_a_defer_not_a_crash
- Every kernel language matches its golden → tests/kernel_parse/parity.rs::every_kernel_language_matches_its_golden
- Torture files extract with CRLF line endings → tests/kernel_parse/parity.rs::torture_files_extract_with_crlf_line_endings
- A broken c file still defers → tests/kernel_parse/parity.rs::a_broken_c_file_still_defers
- The block of an else a do a case and a statement expression parses without an error → tests/kernel_parse/statement_contexts.rs::the_block_of_an_else_a_do_a_case_and_a_statement_expression_parses_without_an_error
- The body of a control statement parses without an error → tests/kernel_parse/statement_contexts.rs::the_body_of_a_control_statement_parses_without_an_error
- Where no statement can stand parses without an error → tests/kernel_parse/statement_contexts.rs::where_no_statement_can_stand_parses_without_an_error
- A statement macro before a block has a reference from its enclosing function → tests/kernel_parse/statement_references.rs::is_still_used_by_a_function_that_writes_it_before_a_block
- A statement macro followed by another statement retains its reference without a semicolon → tests/kernel_parse/statement_references.rs::is_still_used_when_the_next_statement_stands_where_its_semicolon_would_be
- Consecutive statement macros without semicolons each retain a reference → tests/kernel_parse/statement_references.rs::is_still_used_in_a_run_of_them_each_without_its_semicolon
- Multiline, labelled and nested statements preserve their macro references → tests/kernel_parse/statement_references.rs::is_still_used_over_lines_after_a_label_and_in_a_nested_block

## extract_file_within
- A language outside the kernel is refused before any budget → tests/kernel_parse/extract_file_within.rs::a_language_outside_the_kernel_is_refused_before_any_budget
- Parse budget timeout returns fork timeout result → tests/kernel_parse/parse_budget_timeout.rs::parse_budget_timeout_returns_fork_timeout_result

## extract_script_block
- Extracts the block with the kernel at block relative lines → tests/sfc/extract_script_block.rs::extracts_the_block_with_the_kernel_at_block_relative_lines
- A block the kernel declines gives a warning only → tests/sfc/extract_script_block.rs::a_block_the_kernel_declines_gives_a_warning_only

## fold_script_result
- Drops the block file and moves the rest down into the component → tests/sfc/fold_script_result.rs::drops_the_block_file_and_moves_the_rest_down_into_the_component
- A module level block keeps its calls on the file → tests/sfc/fold_script_result.rs::a_module_level_block_keeps_its_calls_on_the_file
- A per instance block gives its top level doing to the component → tests/sfc/fold_script_result.rs::a_per_instance_block_gives_its_top_level_doing_to_the_component

## script_blocks
- Finds each block with its attributes and content line → tests/sfc/script_blocks.rs::finds_each_block_with_its_attributes_and_content_line
- Needs a space before attributes and takes whitespace before the closing bracket → tests/sfc/script_blocks.rs::needs_a_space_before_attributes_and_takes_whitespace_before_the_closing_bracket
- A self closing script is no block and does not run on to the next close → tests/sfc/script_blocks.rs::a_self_closing_script_is_no_block_and_does_not_run_on_to_the_next_close

## covered_lines
- Body ranges include both ends and skip empty tags → tests/markup.rs::body_ranges_include_both_ends_and_skip_empty_tags

## expression_calls
- Expressions keep offsets and dotted names → tests/markup.rs::expressions_keep_offsets_and_dotted_names

## markup_ref
- Markup references carry the origin → tests/markup.rs::markup_references_carry_the_origin

## pascal_tag_refs
- Tags skip builtins closing tags and covered lines → tests/markup.rs::tags_skip_builtins_closing_tags_and_covered_lines

## sfc_skeleton
- Empty component starts with one containment edge → tests/markup.rs::empty_component_starts_with_one_containment_edge

## pre_parse
- Kotlin pre parse rewrites ranges and borrows unchanged source → tests/selection.rs::kotlin_pre_parse_rewrites_ranges_and_borrows_unchanged_source
- C# blanks its conditional directives → tests/selection.rs::csharp_blanks_its_conditional_directives
- A language without a hook reads its source as written → tests/selection.rs::a_language_without_a_hook_reads_its_source_as_written
- C and C++ choose distinct passes and use the C++ extension → tests/selection.rs::c_and_cpp_choose_distinct_passes_and_use_the_cpp_extension

## kernel_message_error
- A leading cancel marker wins over any defer marker → tests/message.rs::cancellation_requires_a_prefix_and_takes_precedence_over_deferral
- A defer marker anywhere else retains the entire message → tests/message.rs::cancellation_requires_a_prefix_and_takes_precedence_over_deferral
- Other failures retain the message, including embedded cancel markers → tests/message.rs::cancellation_requires_a_prefix_and_takes_precedence_over_deferral

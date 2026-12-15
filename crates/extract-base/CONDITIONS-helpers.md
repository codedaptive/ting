# extract-base
## body_elements
- Keeps whole elements in source order including empty bodies → tests/contracts/body_elements.rs::keeps_whole_elements_in_source_order_including_empty_bodies
- A self closing element consumes its tag before body filtering → tests/contracts/body_elements.rs::a_self_closing_element_consumes_its_tag_before_body_filtering
- Accepts JavaScript whitespace in attributes and closing tags → tests/contracts/body_elements.rs::accepts_javascript_whitespace_in_attributes_and_closing_tags
- A body ends at the first closing tag of its own name → tests/contracts/body_elements.rs::a_body_ends_at_the_first_closing_tag_of_its_own_name
- Matching is case sensitive and requires the exact tag name → tests/contracts/body_elements.rs::matching_is_case_sensitive_and_requires_the_exact_tag_name
- An attribute slash does not make a body element self closing → tests/contracts/body_elements.rs::an_attribute_slash_does_not_make_a_body_element_self_closing
## defining_declaration
- A type with a body used directly in a variable declaration returns that declaration → tests/contracts/defining_declaration.rs::definition_in_a_variable_declaration_has_a_defining_declaration
- Forward types, typedefs and plain types have no defining declaration → tests/contracts/defining_declaration.rs::definition_in_a_variable_declaration_has_a_defining_declaration
## append_cpp_macro_methods
- Mints each definition with a free id and its holders → tests/contracts/definitions.rs::mints_each_definition_with_a_free_id_and_its_holders
- Mints nothing without balanced braces or a defining macro → tests/contracts/definitions.rs::mints_nothing_without_balanced_braces_or_a_defining_macro
- A pasted method name and an anonymous namespace → tests/contracts/definitions.rs::a_pasted_method_name_and_an_anonymous_namespace
- Each overload carries the parameters its expansion writes → tests/contracts/definitions.rs::each_overload_carries_the_parameters_its_expansion_writes
- An explicit specialization is named without its arguments → tests/contracts/definitions.rs::an_explicit_specialization_is_named_without_its_arguments
- What is not a method a macro defines → tests/contracts/definitions.rs::what_is_not_a_method_a_macro_defines
## is_const_declaration
- Direct const qualifiers count even after static → tests/contracts/is_const_declaration.rs::only_direct_const_qualifiers_make_a_declaration_constant
- Pointer-local const, volatile and ordinary declarations do not count → tests/contracts/is_const_declaration.rs::only_direct_const_qualifiers_make_a_declaration_constant
## pre_parse_objc
- A source without macros is borrowed → tests/contracts/pre_parse_objc.rs::zut_a_source_without_macros_is_borrowed
- Rewrites foundation enums and blanks lone macros → tests/contracts/pre_parse_objc.rs::zut_rewrites_foundation_enums_and_blanks_lone_macros
- Blanks above directives and keeps sole body macros → tests/contracts/pre_parse_objc.rs::zut_blanks_above_directives_and_keeps_sole_body_macros
- Keeps offsets past astral characters → tests/contracts/pre_parse_objc.rs::zut_keeps_offsets_past_astral_characters
## sfc_script_language
- The ts and typescript attribute values select TypeScript for Vue and Svelte → tests/contracts/sfc_script_language.rs::ts_and_typescript_are_typescript_for_every_host
- Vue accepts TSX → tests/contracts/sfc_script_language.rs::tsx_is_tsx_in_vue_only_and_the_rest_is_javascript
- Svelte TSX, unknown values and missing attributes use JavaScript → tests/contracts/sfc_script_language.rs::tsx_is_tsx_in_vue_only_and_the_rest_is_javascript
## extract_tree_sitter_timed
- Every node has the same timestamp within the call → tests/contracts/tree_sitter_timed.rs::zit_every_node_has_the_same_timestamp_within_the_call
- Duration is set by the wrapper → tests/contracts/tree_sitter_timed.rs::zit_duration_is_set_by_the_wrapper
- Value refs environment controls file constant reads → tests/contracts/tree_sitter_timed.rs::zit_value_refs_environment_controls_file_constant_reads
- Set token returns cancelled → tests/contracts/tree_sitter_timed.rs::zit_set_token_returns_cancelled
## unnamed_type_variable_name
- Anonymous struct, union and enum definitions take the first variable name through wrappers → tests/contracts/unnamed_type_variable_name.rs::unnamed_definitions_take_the_first_variable_name
- Tagged types and function declarators do not borrow a name → tests/contracts/unnamed_type_variable_name.rs::unnamed_definitions_take_the_first_variable_name
## preprocess::c and preprocess::cpp
- Blanks markup before a declaration and leaves statements → tests/preprocess/blank_annotation_macro_calls.rs::blanks_markup_before_a_declaration_and_leaves_statements
- C keeps a macro that is the return type → tests/preprocess/blank_annotation_macro_calls.rs::c_keeps_a_macro_that_is_the_return_type
- Raw string arguments neither unbalance nor hide a call → tests/preprocess/blank_annotation_macro_calls.rs::raw_string_arguments_neither_unbalance_nor_hide_a_call
## preprocess::c
- Blanks a macro alone on its line before a declaration → tests/preprocess/blank_lone_macro_lines.rs::blanks_a_macro_alone_on_its_line_before_a_declaration
- Macro lines in a row are each judged → tests/preprocess/blank_lone_macro_lines.rs::macro_lines_in_a_row_are_each_judged
- Leaves operands short or plain words and expression continuations → tests/preprocess/blank_lone_macro_lines.rs::leaves_operands_short_or_plain_words_and_expression_continuations
- Blanks C23 auto and leaves the storage class reading → tests/preprocess/blank_c_auto_inference.rs::blanks_c23_auto_and_leaves_the_storage_class_reading
- Empties a statement macro with designators → tests/preprocess/blank_c_designated_macro_args.rs::empties_a_statement_macro_with_designators
- Leaves comparisons non statements and raw designators → tests/preprocess/blank_c_designated_macro_args.rs::leaves_comparisons_non_statements_and_raw_designators
- Blanks listed annotations as words but not before arguments → tests/preprocess/blank_c_kernel_annotations.rs::blanks_listed_annotations_as_words_but_not_before_arguments
- Rewrites container of only alongside an annotation → tests/preprocess/blank_c_kernel_annotations.rs::rewrites_container_of_only_alongside_an_annotation
- Blanks the dots of a named variadic parameter → tests/preprocess/blank_c_named_variadic_define_dots.rs::blanks_the_dots_of_a_named_variadic_parameter
- Leaves standard variadics and other lines → tests/preprocess/blank_c_named_variadic_define_dots.rs::leaves_standard_variadics_and_other_lines
- Blanks the keyword of a bare type argument → tests/preprocess/blank_c_type_keyword_args.rs::blanks_the_keyword_of_a_bare_type_argument
- Leaves declarations casts and excluded heads → tests/preprocess/blank_c_type_keyword_args.rs::leaves_declarations_casts_and_excluded_heads
- An astral character counts as two units before the blanked argument → tests/preprocess/blank_c_type_keyword_args.rs::an_astral_character_before_shifts_the_blank_as_in_the_fork
- Whole statement groups stay → tests/preprocess/blank_c_unbalanced_conditional_branches.rs::whole_statement_groups_stay
- A balanced damaged group keeps every branch without its directives → tests/preprocess/blank_c_unbalanced_conditional_branches.rs::a_balanced_damaged_group_keeps_every_branch_without_its_directives
- An unbalanced feature test keeps its else branch → tests/preprocess/blank_c_unbalanced_conditional_branches.rs::an_unbalanced_feature_test_keeps_its_else_branch
- If zero keeps its live branch and CRLF survives → tests/preprocess/blank_c_unbalanced_conditional_branches.rs::if_zero_keeps_its_live_branch_and_crlf_survives
- Braces in comments do not count → tests/preprocess/blank_c_unbalanced_conditional_branches.rs::braces_in_comments_do_not_count
- Blanks a multi token type argument → tests/preprocess/blank_c_va_arg_type_args.rs::blanks_a_multi_token_type_argument
- Leaves single tokens and function pointer types → tests/preprocess/blank_c_va_arg_type_args.rs::leaves_single_tokens_and_function_pointer_types
- A three-letter macro before a function definition is blanked → tests/preprocess/offsets.rs::leading_attributes_require_three_letters_and_a_definition
- Short tokens and ordinary calls are unchanged → tests/preprocess/offsets.rs::leading_attributes_require_three_letters_and_a_definition
- Applies the c passes and keeps every offset → tests/preprocess/pre_parse_c.rs::applies_the_c_passes_and_keeps_every_offset
- Directive lines come back and CUDA markers are blanked → tests/preprocess/pre_parse_c.rs::directive_lines_come_back_and_cuda_markers_are_blanked
- Raw string contents are untouched → tests/preprocess/pre_parse_c.rs::raw_string_contents_are_untouched
- Rewrites into the declaration keeping the name and tail offsets → tests/preprocess/rewrite_c_prefixed_decl_macro_initializers.rs::rewrites_into_the_declaration_keeping_the_name_and_tail_offsets
- Only prefixed two argument initializers become declarations → tests/preprocess/rewrite_c_prefixed_decl_macro_initializers.rs::only_prefixed_two_argument_initializers_become_declarations
- Rewrites in place and leaves the define and comments alone → tests/preprocess/rewrite_foundation_enum_macros.rs::rewrites_in_place_and_leaves_the_define_and_comments_alone
- Takes every macro with or without typedef → tests/preprocess/rewrite_foundation_enum_macros.rs::takes_every_macro_with_or_without_typedef
- Keeps every line and column and a CRLF line end → tests/preprocess/statement_offsets.rs::keeps_every_line_and_column_and_a_crlf_line_end
- A conditional branch that leaves a brace open does not lose the rest of the file → tests/preprocess/statement_offsets.rs::a_conditional_branch_that_leaves_a_brace_open_does_not_lose_the_rest_of_the_file
- A surrogate pair before or inside the call keeps every UTF-16 offset → tests/preprocess/statement_offsets.rs::a_surrogate_pair_before_or_inside_the_call_keeps_every_utf16_offset
## preprocess::cpp
- Blanks an API macro before a declaration → tests/preprocess/blank_cpp_api_prefix_macros.rs::blanks_an_api_macro_before_a_declaration
- Leaves value uses → tests/preprocess/blank_cpp_api_prefix_macros.rs::leaves_value_uses
- Blanks unreal annotations mid line → tests/preprocess/blank_cpp_inline_annotation_macros.rs::blanks_unreal_annotations_mid_line
- Leaves other names and raw strings → tests/preprocess/blank_cpp_inline_annotation_macros.rs::leaves_other_names_and_raw_strings
- Blanks specifiers launch bounds and launch configs → tests/preprocess/blank_cuda_constructs.rs::blanks_specifiers_launch_bounds_and_launch_configs
- Leaves unbalanced long or statement crossing chevrons and longer words → tests/preprocess/blank_cuda_constructs.rs::leaves_unbalanced_long_or_statement_crossing_chevrons_and_longer_words
- Flattens a conditional inside an initializer list → tests/preprocess/flatten_mid_statement_conditionals.rs::flattens_a_conditional_inside_an_initializer_list
- Leaves conditionals between declarations → tests/preprocess/flatten_mid_statement_conditionals.rs::leaves_conditionals_between_declarations
- A hash in a block comment is no directive and CRLF is kept → tests/preprocess/flatten_mid_statement_conditionals.rs::a_hash_in_a_block_comment_is_no_directive_and_crlf_is_kept
- Rewrites interface definitions with evidence → tests/preprocess/normalize_cpp_com_interfaces.rs::rewrites_interface_definitions_with_evidence
- Leaves interfaces without evidence and masked text → tests/preprocess/normalize_cpp_com_interfaces.rs::leaves_interfaces_without_evidence_and_masked_text
- Each strong CUDA marker enables the pass → tests/preprocess/offsets.rs::only_strong_cuda_markers_enable_the_pass
- Empty input, dim3 and launch syntax alone do not enable it → tests/preprocess/offsets.rs::only_strong_cuda_markers_enable_the_pass
- Restore the directive and its continuation through CRLF → tests/preprocess/offsets.rs::directives_restore_continuations_and_leave_code_blanked
- Non-directive lines keep their blanked text → tests/preprocess/offsets.rs::directives_restore_continuations_and_leave_code_blanked
- C++ class-head macros are blanked in code and left intact inside comments and strings → tests/preprocess/offsets.rs::class_heads_are_masked_but_api_prefixes_are_textual
- The separate API-prefix pass blanks visibility prefixes even inside comments and strings → tests/preprocess/offsets.rs::class_heads_are_masked_but_api_prefixes_are_textual
- The protobuf attribute shapes lose their macros → tests/preprocess/pre_parse_cpp.rs::the_protobuf_attribute_shapes_lose_their_macros
- Metal and CUDA are gated on the extension or content → tests/preprocess/pre_parse_cpp.rs::metal_and_cuda_are_gated_on_the_extension_or_content
- Directives and raw strings come back → tests/preprocess/pre_parse_cpp.rs::directives_and_raw_strings_come_back
- Rewrites access macros to padded keywords → tests/preprocess/rewrite_cpp_access_macros.rs::rewrites_access_macros_to_padded_keywords
- Leaves other labels scopes and short names → tests/preprocess/rewrite_cpp_access_macros.rs::leaves_other_labels_scopes_and_short_names
## preprocess::csharp
- Conditional lines keep both branches and UTF-16 columns → tests/preprocess/offsets.rs::conditional_lines_keep_both_branches_and_utf16_columns
## preprocess::kotlin
- Composes all four Kotlin passes → tests/preprocess/pre_parse_kotlin.rs::composes_all_four_kotlin_passes
- Leaves near misses alone → tests/preprocess/pre_parse_kotlin.rs::leaves_near_misses_alone
- Rewrites when guards → tests/preprocess/rewrite_newer_kotlin_syntax.rs::rewrites_when_guards
- Leaves non guard if and branch body if → tests/preprocess/rewrite_newer_kotlin_syntax.rs::leaves_non_guard_if_and_branch_body_if
- Blanks multi dollar string prefixes → tests/preprocess/rewrite_newer_kotlin_syntax.rs::blanks_multi_dollar_string_prefixes
- Leaves multi dollars after word dollar or quote → tests/preprocess/rewrite_newer_kotlin_syntax.rs::leaves_multi_dollars_after_word_dollar_or_quote
- Rewrites nullable receiver only before arrow → tests/preprocess/rewrite_newer_kotlin_syntax.rs::rewrites_nullable_receiver_only_before_arrow
- Keeps UTF-16 offsets after supplementary character → tests/preprocess/rewrite_newer_kotlin_syntax.rs::keeps_utf16_offsets_after_supplementary_character
- Matches the fork on guard edge cases → tests/preprocess/rewrite_newer_kotlin_syntax.rs::matches_the_fork_on_guard_edge_cases
- Matches the fork on dollar and nullable receiver edge cases → tests/preprocess/rewrite_newer_kotlin_syntax.rs::matches_the_fork_on_dollar_and_nullable_receiver_edge_cases
## c_include_import
- System includes drop angle brackets but retain the signature → tests/shared.rs::include_paths_and_computed_includes_are_distinct
- Quoted includes retain their content and signature → tests/shared.rs::include_paths_and_computed_includes_are_distinct
- Computed include paths are declined → tests/shared.rs::include_paths_and_computed_includes_are_distinct
## c_type_alias_kind
- Enum, struct and union definitions supply their own alias kind → tests/shared.rs::typedefs_need_a_body
- A forward declaration supplies no alias kind → tests/shared.rs::typedefs_need_a_body
## normalize_cpp_return_type
- Empty, built-in and invalid type names give no receiver → tests/shared.rs::return_types_exclude_builtins_and_non_identifiers
- Qualified, templated and wrapped classes give the bare class name → tests/shared.rs::return_types_exclude_builtins_and_non_identifiers
## component_name
- Both path separators select the final name → tests/shared.rs::component_suffixes_obey_the_host_case_rule
- Razor suffixes ignore case while Vue suffixes respect it → tests/shared.rs::component_suffixes_obey_the_host_case_rule
- A trailing separator preserves the full path → tests/shared.rs::component_suffixes_obey_the_host_case_rule
- Empty input with no suffix gives the empty name → tests/shared.rs::component_suffixes_obey_the_host_case_rule
## component_node
- Empty components start and end on line one at column zero → tests/shared.rs::component_spans_cover_the_last_line_even_when_empty
- The final line sets the end column, including a trailing newline → tests/shared.rs::component_spans_cover_the_last_line_even_when_empty
- The component is exported with the supplied timestamp and qualified name → tests/shared.rs::component_spans_cover_the_last_line_even_when_empty
## js_trimmed
- Trim BOM and Unicode spaces at both ends → tests/shared.rs::trimming_includes_bom_and_preserves_next_line
- Keep U+0085 at both ends → tests/shared.rs::trimming_includes_bom_and_preserves_next_line
- Whitespace alone gives empty text → tests/shared.rs::trimming_includes_bom_and_preserves_next_line
## is_js_word
- ASCII letters, digits and underscores are accepted even with an initial digit → tests/shared.rs::words_allow_digits_at_the_start_but_require_ascii_word_characters
- Empty text, non-ASCII letters, whitespace and punctuation fail → tests/shared.rs::words_allow_digits_at_the_start_but_require_ascii_word_characters
## named_child_of_kind
- The first matching named child wins → tests/shared.rs::first_named_child_matches_only_direct_children_of_that_kind
- Unnamed punctuation and deeper descendants do not match → tests/shared.rs::first_named_child_matches_only_direct_children_of_that_kind

# extract-pascal

## dfm::is_form_path and dfm::extract_dfm
- DFM and FMX extensions select form extraction regardless of case → tests/forms.rs::form_extensions_in_any_case
- Other extensions and dot files are source → tests/forms.rs::other_extensions_and_dot_files_are_source
- Nested form ranges edges and events → tests/forms.rs::nested_form_ranges_edges_and_events
- JavaScript whitespace matches form and event lines → tests/forms.rs::javascript_whitespace_matches_form_and_event_lines
- An unclosed component ends at its declaration in UTF-16 units → tests/forms.rs::an_unclosed_component_ends_at_its_declaration_in_utf16_units
- Unmatched ends and invalid handlers leave the file scope intact → tests/forms.rs::unmatched_ends_and_invalid_handlers_leave_the_file_scope_intact

## PascalExtractor
- Unnamed program uses filename → tests/graphs.rs::unnamed_program_uses_filename
- Authentication classes and imports → tests/graphs.rs::authentication_classes_and_imports
- Records enums and nested types → tests/graphs.rs::records_enums_and_nested_types
- Calls in receivers arguments and callbacks → tests/graphs.rs::calls_in_receivers_arguments_and_callbacks
- Fluent chains keep the factory and typecast receivers → tests/graphs.rs::fluent_chains_keep_the_factory_and_typecast_receivers
- Expression and statement calls → tests/graphs.rs::expression_and_statement_calls
- Parameter attributes survive in written signatures → tests/graphs.rs::parameter_attributes_survive_in_written_signatures
- Typed loops and anonymous methods → tests/graphs.rs::typed_loops_and_anonymous_methods
- Nested routines keep their scope and constant reads → tests/graphs.rs::nested_routines_keep_their_scope_and_constant_reads
- Broken scripts and partial trees keep local owners → tests/graphs.rs::broken_scripts_and_partial_trees_keep_local_owners
- Recovery after lost unit and class headers → tests/graphs.rs::recovery_after_lost_unit_and_class_headers
- Parenthesis free calls exclude data and locally shadowed names → tests/graphs.rs::parenthesis_free_calls_exclude_data_and_locally_shadowed_names
- Initialization and finalization calls → tests/graphs.rs::initialization_and_finalization_calls
- Method pointers and event handlers → tests/graphs.rs::method_pointers_and_event_handlers
- Intrinsics and shadowed system names → tests/graphs.rs::intrinsics_and_shadowed_system_names
- Qualified units and overloaded receivers → tests/graphs.rs::qualified_units_and_overloaded_receivers
- Inherited constructors and chained dereferences → tests/graphs.rs::inherited_constructors_and_chained_dereferences
- With statements and indexed receivers → tests/graphs.rs::with_statements_and_indexed_receivers
- Inline shadowing and forward nested routines → tests/graphs.rs::inline_shadowing_and_forward_nested_routines
- Conditional bodies retain calls on both branches → tests/graphs.rs::conditional_bodies_retain_calls_on_both_branches
- Include fragment → tests/graphs.rs::include_fragment
- Signature is args alone return alone or both → tests/metadata.rs::signature_is_args_alone_return_alone_or_both
- A dotted return type is not a bare name → tests/metadata.rs::a_dotted_return_type_is_not_a_bare_name
- Return type trims JavaScript whitespace only → tests/metadata.rs::return_type_trims_javascript_whitespace_only
- Strict sections and sections without a keyword → tests/metadata.rs::strict_sections_and_sections_without_a_keyword
- Routines outside a class are not static and have no visibility → tests/metadata.rs::routines_outside_a_class_are_not_static_and_have_no_visibility

## PascalExtractor::pre_parse
- Preparse fast path returns source unchanged → tests/limits.rs::preparse_fast_path_returns_source_unchanged
- Preparse keeps UTF-16 offsets after non ascii comment and identifier → tests/limits.rs::preparse_keeps_utf16_offsets_after_non_ascii_comment_and_identifier
- Preparse attribute at limit is blanked → tests/limits.rs::preparse_attribute_at_limit_is_blanked
- Preparse attribute over limit is unchanged → tests/limits.rs::preparse_attribute_over_limit_is_unchanged
- Preparse loop type under limit is blanked → tests/limits.rs::preparse_loop_type_under_limit_is_blanked
- Preparse loop type at limit is unchanged → tests/limits.rs::preparse_loop_type_at_limit_is_unchanged
- Preparse property override under limit is blanked → tests/limits.rs::preparse_property_override_under_limit_is_blanked
- Preparse property override at limit is unchanged → tests/limits.rs::preparse_property_override_at_limit_is_unchanged
- Preparse header under limit blanks following directives → tests/limits.rs::preparse_header_under_limit_blanks_following_directives
- Preparse header at limit leaves following directives → tests/limits.rs::preparse_header_at_limit_leaves_following_directives
- Preparse record under limit is rewritten → tests/limits.rs::preparse_record_under_limit_is_rewritten
- Preparse record at limit is unchanged → tests/limits.rs::preparse_record_at_limit_is_unchanged
- Incomplete syntax does not consume following code → tests/recovery.rs::incomplete_syntax_does_not_consume_following_code
- Comments and strings hide directives labels and declarations → tests/recovery.rs::comments_and_strings_hide_directives_labels_and_declarations
- Trailing labels and reraises are distinct from assembler labels and exceptions → tests/recovery.rs::trailing_labels_and_reraises_are_distinct_from_assembler_labels_and_exceptions
- A conditional after then wraps an unterminated branch without stealing else → tests/recovery.rs::a_conditional_after_then_wraps_an_unterminated_branch_without_stealing_else
- Unsupported delphi constructs parse as complete units → tests/syntax.rs::unsupported_delphi_constructs_parse_as_complete_units
- Preparse wraps case alternatives → tests/syntax.rs::preparse_wraps_case_alternatives
- Preparse rewrites anonymous record → tests/syntax.rs::preparse_rewrites_anonymous_record
- Preparse rewrites packed record before end → tests/syntax.rs::preparse_rewrites_packed_record_before_end
- Preparse replaces reraise before end with statement → tests/syntax.rs::preparse_replaces_reraise_before_end_with_statement
- Preparse leaves supported delphi syntax → tests/syntax.rs::preparse_leaves_supported_delphi_syntax
- Preparse blanks loop var and generic type across CRLF → tests/syntax.rs::preparse_blanks_loop_var_and_generic_type_across_crlf
- Preparse leaves other for forms → tests/syntax.rs::preparse_leaves_other_for_forms
- Preparse blanks only parameter attributes across CRLF → tests/syntax.rs::preparse_blanks_only_parameter_attributes_across_crlf
- Preparse leaves brackets outside parameters → tests/syntax.rs::preparse_leaves_brackets_outside_parameters
- Preparse preserves UTF-16 length and line break positions → tests/syntax.rs::preparse_preserves_utf16_length_and_line_break_positions

## pascal_grammar
- Native pascal trees match the reference wasm → tests/parse_comparison.rs::native_pascal_trees_match_the_forks_wasm

- The Pascal adapter passes the shared language contract → tests/language.rs::pascal_grammar

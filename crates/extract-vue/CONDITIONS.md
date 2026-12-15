# extract-vue

## extract_vue
- File, component and script form a containment chain with one parent each → tests/contracts/component/ownership.rs::a_file_holding_the_component_holding_the_script_one_parent_each
- The component owns setup calls, and the file owns imports and plain script calls → tests/contracts/component/ownership.rs::script_setup_calls_go_to_the_component_imports_and_plain_script_calls_to_the_file
- A TSX script keeps its types and the calls inside its JSX → tests/contracts/component/ownership.rs::a_tsx_script_keeps_its_types_and_the_calls_inside_its_jsx
- A self closing script src leaves the markup after it out and the setup block whole → tests/contracts/component/ownership.rs::a_self_closing_script_src_leaves_the_markup_after_it_out_and_the_setup_block_whole
- The component and its script symbols → tests/contracts/component.rs::the_component_and_its_script_symbols
- The Vue component owns both setup and template calls under LF and CRLF → tests/contracts/component.rs::script_setup_calls_and_template_calls_are_the_component_s_lf_and_crlf
- Options API methods own their calls and template handlers reach them → tests/contracts/component.rs::options_api_methods_own_their_calls_and_template_handlers_reach_them
- Template component usages and a template only file → tests/contracts/component.rs::template_component_usages_and_a_template_only_file
- Both script blocks and containment → tests/contracts/component.rs::both_script_blocks_and_containment
- Incomplete options do not create partial methods → tests/contracts/component.rs::incomplete_options_do_not_create_partial_methods
- defineComponent, Vue.extend and Vue.component emit members only with an options object → tests/contracts/component.rs::reads_define_component_vue_extend_and_vue_component_and_nothing_without_an_options_object
- Finds calls in interpolations bindings directives and handlers at their offsets → tests/contracts/vue_template_calls.rs::finds_calls_in_interpolations_bindings_directives_and_handlers_at_their_offsets
- Names a member call by its path → tests/contracts/vue_template_calls.rs::names_a_member_call_by_its_path
- Skips names the template binds → tests/contracts/vue_template_calls.rs::skips_names_the_template_binds
- Skips what is never project code → tests/contracts/vue_template_calls.rs::skips_what_is_never_project_code
- Reads a CRLF file the same way → tests/contracts/vue_template_calls.rs::reads_a_crlf_file_the_same_way
- Setup and root template calls appear once on their own source lines → tests/contracts/vue_template_calls.rs::setup_and_compiled_template_calls_have_distinct_source_lines
- Comments, v-pre, plain attributes and i18n blocks supply no template calls → tests/contracts/vue_template_calls.rs::setup_and_compiled_template_calls_have_distinct_source_lines
- An unsupported template language supplies no calls → tests/contracts/vue_template_calls.rs::unsupported_template_languages_are_ignored_and_setup_can_stand_alone
- A setup-only component still owns its initializer call → tests/contracts/vue_template_calls.rs::unsupported_template_languages_are_ignored_and_setup_can_stand_alone
- Offsets are UTF-16 units → tests/contracts/vue_template_calls.rs::offsets_are_utf16_units
- A template call in an attribute of a self-closing script retains its location → tests/contracts/vue_template_calls.rs::finds_a_call_in_a_self_closing_script_s_attribute_in_the_template
- An unclosed root keeps complete expressions and skips unfinished literals → tests/contracts/vue_template_calls.rs::an_unclosed_root_keeps_complete_expressions_and_skips_unfinished_literals

# extract-preparse-ccpp

## CExtractor and CppExtractor
- C extractor torture matches fork → tests/contracts/c_extractor.rs::u3_ccpp_c_extractor_torture_matches_fork
- Anonymous member types belong to the holder → tests/contracts/c_extractor.rs::frey_sibling_anonymous_member_types_belong_to_the_holder
- C hooks name anonymous definitions and classify typedefs → tests/contracts/c_hooks.rs::c_hooks_name_anonymous_definitions_and_classify_typedefs
- C include hook emits system and quoted imports → tests/contracts/c_hooks.rs::c_include_hook_emits_system_and_quoted_imports
- C const and return type hooks read the parsed declaration → tests/contracts/c_metadata.rs::c_const_and_return_type_hooks_read_the_parsed_declaration
- C++ extractor torture matches fork → tests/contracts/cpp_extractor.rs::u3_ccpp_cpp_extractor_torture_matches_fork
- References are positioned on the written type name → tests/contracts/cpp_extractor.rs::frey_sibling_references_are_positioned_on_the_written_type_name
- C++ hooks resolve names receivers and class scope → tests/contracts/cpp_hooks.rs::cpp_hooks_resolve_names_receivers_and_class_scope
- C++ hooks classify pure virtuals and reject misparsed names → tests/contracts/cpp_hooks.rs::cpp_hooks_classify_pure_virtuals_and_reject_misparsed_names
- C++ include hook emits system and quoted imports → tests/contracts/cpp_hooks.rs::cpp_include_hook_emits_system_and_quoted_imports
- Only unambiguous macro definitions supply a function name → tests/contracts/cpp_hooks.rs::only_unambiguous_macro_definitions_supply_a_function_name
- A prior declarator macro names the function in both languages → tests/contracts/cpp_hooks.rs::a_prior_declarator_macro_names_the_function_in_both_languages
- Constructor signatures include parameters and prototype semicolon → tests/contracts/cpp_metadata.rs::constructor_signatures_include_parameters_and_prototype_semicolon
- Visibility uses the first access specifier in the body → tests/contracts/cpp_metadata.rs::visibility_uses_the_first_access_specifier_in_the_body

- The C adapter passes the shared language contract → tests/language.rs::c_grammar

- The Cpp adapter passes the shared language contract → tests/language.rs::cpp_grammar

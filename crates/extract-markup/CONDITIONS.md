# extract-markup

## extract_markup_file
- The languages not handled here are not markup → tests/contracts/extract_markup_file.rs::the_languages_not_handled_here_are_not_markup
- Nix goes through the generic native extractor → tests/contracts/extract_markup_file.rs::nix_goes_through_the_generic_native_extractor
- Pascal forms go through the dfm extractor case insensitively → tests/contracts/extract_markup_file.rs::pascal_forms_go_through_the_dfm_extractor_case_insensitively
- Pascal source goes through the native walker → tests/contracts/extract_markup_file.rs::pascal_source_goes_through_the_native_walker
- Erlang goes through the generic native extractor → tests/contracts/extract_markup_file.rs::erlang_goes_through_the_generic_native_extractor
- Terraform goes through the generic native extractor → tests/contracts/extract_markup_file.rs::terraform_goes_through_the_generic_native_extractor
- Every liquid fixture matches its golden → tests/contracts/liquid_fixtures.rs::every_liquid_fixture_matches_its_golden
- Every xml fixture matches its golden → tests/contracts/markup_fixtures.rs::every_xml_fixture_matches_its_golden
- File level fixtures give an empty result → tests/contracts/markup_fixtures.rs::file_level_fixtures_give_an_empty_result
- Every sfc fixture matches its golden → tests/contracts/sfc_fixtures.rs::every_sfc_fixture_matches_its_golden
- A block the kernel declines gives a warning and the rest still extracts → tests/contracts/sfc_fixtures.rs::a_block_the_kernel_declines_gives_a_warning_and_the_rest_still_extracts

## extract_markup_file_with
- A set token stops native grammar dispatch → tests/contracts/extract_markup_file_with.rs::grammar_walkers_stop_on_cancellation
- Cfml and script components extract even when cancelled → tests/contracts/extract_markup_file_with.rs::cfml_and_script_components_extract_even_when_cancelled
- Objective-C dispatch extracts class and method → tests/contracts/extract_markup_file_with.rs::zit_objc_dispatch_extracts_class_and_method
- Cfquery dispatch extracts hash expression call → tests/contracts/extract_markup_file_with.rs::zit_cfquery_dispatch_extracts_hash_expression_call

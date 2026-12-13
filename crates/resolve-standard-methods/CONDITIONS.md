# Conditions

- Is std method name public path dispatches by language: tests/is_std_method_name.rs::is_std_method_name_public_path_dispatches_by_language
- U3 rust names the shared broad list and leaves out the owner specific ones: tests/is_std_method_name.rs::u3_rust_names_the_shared_broad_list_and_leaves_out_the_owner_specific_ones
- Vbnet answers from csharps list in any case: tests/is_std_method_name.rs::vbnet_answers_from_csharps_list_in_any_case
- go_std_method_name recognizes String and excludes common project names: tests/is_std_method_name.rs::go_names_are_specific_to_receiver_guesses
- is_std_method_name keeps Go out of the public collision table: tests/is_std_method_name.rs::go_names_are_specific_to_receiver_guesses
- rust_std_method_name includes unwrap and omits get: tests/is_std_method_name.rs::go_names_are_specific_to_receiver_guesses

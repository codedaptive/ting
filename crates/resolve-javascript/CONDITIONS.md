# Conditions

- Console math and json calls are dropped in the js family: tests/is_js_built_in_dropped_call.rs::console_math_and_json_calls_are_dropped_in_the_js_family
- Other names and other languages are kept: tests/is_js_built_in_dropped_call.rs::other_names_and_other_languages_are_kept
- Class field caller links parent method: tests/match_js_super_call.rs::class_field_caller_links_parent_method
- Static caller skips instance method: tests/match_js_super_call.rs::static_caller_skips_instance_method
- Not written on super is left alone: tests/match_js_super_call.rs::not_written_on_super_is_left_alone
- Object literal method is left alone: tests/match_js_super_call.rs::object_literal_method_is_left_alone
- Parent imported under an alias links its method: tests/parent_imports.rs::parent_imported_under_an_alias_links_its_method
- Default imported parent links its method: tests/parent_imports.rs::default_imported_parent_links_its_method
- Aliased implemented class is not a parent: tests/parent_imports.rs::aliased_implemented_class_is_not_a_parent

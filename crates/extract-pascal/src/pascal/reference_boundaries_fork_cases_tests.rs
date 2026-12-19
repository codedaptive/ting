// codechi:test zut
use super::fork_case_tests_support::compare;

macro_rules! case {
    ($(#[$attr:meta])* $test:ident, $file:literal) => {
        #[test]
        #[ignore = "reads fixtures from disk"]
        $(#[$attr])*
        fn $test() {
            compare(include_str!(concat!("../../fixtures/fork_cases/reference_boundaries/", $file, ".pas")),
                include_str!(concat!("../../fixtures/fork_cases/reference_boundaries/", $file, ".pas.fork.rows")));
        }
    };
}

// pascal-reference-boundaries.test.ts:65
case!(fork_cases_remaining_overloaded_receivers, "line_66");
// pascal-reference-boundaries.test.ts:81
case!(fork_cases_remaining_constructed_receiver, "line_85_argument");
// pascal-reference-boundaries.test.ts:81
case!(fork_cases_remaining_inherited_constructor, "line_85_inherited");
// pascal-reference-boundaries.test.ts:103
case!(fork_cases_remaining_pointer_plain, "line_107_plain");
// pascal-reference-boundaries.test.ts:103
case!(fork_cases_remaining_pointer_address, "line_107_address");
// pascal-reference-boundaries.test.ts:126
case!(fork_cases_remaining_external_event, "line_127");
// pascal-reference-boundaries.test.ts:144
case!(fork_cases_remaining_callback_factory, "line_145");
// pascal-reference-boundaries.test.ts:162
case!(fork_cases_remaining_handler_before_else, "line_166_else");
// pascal-reference-boundaries.test.ts:162
case!(fork_cases_remaining_handler_before_end, "line_166_end");
// pascal-reference-boundaries.test.ts:184
case!(fork_cases_remaining_forward_class_chain, "line_185");
// pascal-reference-boundaries.test.ts:198
case!(fork_cases_remaining_self_root_receiver, "line_199");
// pascal-reference-boundaries.test.ts:215
case!(fork_cases_remaining_imported_receiver_globals, "line_217");
// pascal-reference-boundaries.test.ts:215
case!(fork_cases_remaining_imported_receiver_main, "line_226");
// pascal-reference-boundaries.test.ts:236
case!(fork_cases_remaining_unit_qualified_builders, "line_238");
// pascal-reference-boundaries.test.ts:236
case!(fork_cases_remaining_unit_qualified_main, "line_244");
// pascal-reference-boundaries.test.ts:254
case!(fork_cases_remaining_inline_shadow, "line_255");
// pascal-reference-boundaries.test.ts:276
case!(fork_cases_remaining_as_cast, "line_277");
// pascal-reference-boundaries.test.ts:287
case!(fork_cases_remaining_indexed_receiver, "line_288");
// pascal-reference-boundaries.test.ts:298
case!(fork_cases_remaining_external_receiver, "line_299");
// pascal-reference-boundaries.test.ts:310
case!(fork_cases_remaining_nested_shadow_local, "line_314_local");
// pascal-reference-boundaries.test.ts:310
case!(fork_cases_remaining_nested_shadow_field, "line_314_field");
// pascal-reference-boundaries.test.ts:333
case!(fork_cases_remaining_unrelated_parameters, "line_334");
// pascal-reference-boundaries.test.ts:355
case!(fork_cases_remaining_field_hides_method, "line_356");
// pascal-reference-boundaries.test.ts:374
case!(fork_cases_remaining_expression_calls, "line_375");
// pascal-reference-boundaries.test.ts:417
case!(fork_cases_remaining_instance_chain, "line_418");
// pascal-reference-boundaries.test.ts:461
case!(fork_cases_remaining_method_pointer_provider, "line_463");
// pascal-reference-boundaries.test.ts:461
case!(fork_cases_remaining_method_pointer_consumer, "line_478");
// pascal-reference-boundaries.test.ts:526
case!(fork_cases_remaining_constructor_chain, "line_527");
// pascal-reference-boundaries.test.ts:554
case!(fork_cases_remaining_qualified_logger, "line_556");
// pascal-reference-boundaries.test.ts:554
case!(fork_cases_remaining_qualified_logger_caller, "line_562");
// pascal-reference-boundaries.test.ts:574
case!(fork_cases_remaining_dotted_unit, "line_576");
// pascal-reference-boundaries.test.ts:574
case!(fork_cases_remaining_dotted_unit_caller, "line_584");
// pascal-reference-boundaries.test.ts:599
case!(fork_cases_remaining_external_type_chain, "line_600");
// pascal-reference-boundaries.test.ts:621
case!(fork_cases_remaining_routine_type_locals, "line_622");
// pascal-reference-boundaries.test.ts:655
case!(fork_cases_remaining_address_method_pointer, "line_656");
// pascal-reference-boundaries.test.ts:682
case!(fork_cases_remaining_event_named_data, "line_683");
// pascal-reference-boundaries.test.ts:705
case!(fork_cases_remaining_nested_receiver_locals, "line_706");
// pascal-reference-boundaries.test.ts:725
case!(fork_cases_remaining_own_name_list, "line_726");
// pascal-reference-boundaries.test.ts:753
case!(fork_cases_remaining_class_reference_type, "line_754");
// pascal-reference-boundaries.test.ts:776
case!(fork_cases_remaining_unrelated_name_list, "line_777");
// pascal-reference-boundaries.test.ts:804
case!(fork_cases_remaining_pointer_receiver, "line_805");
// pascal-reference-boundaries.test.ts:835
case!(fork_cases_remaining_explicit_dereference_chain, "line_836");
// pascal-reference-boundaries.test.ts:876
case!(fork_cases_remaining_with_body_chain, "line_877");
// pascal-reference-boundaries.test.ts:905
case!(fork_cases_remaining_implicit_pointer_chain, "line_906");
// pascal-reference-boundaries.test.ts:929
case!(fork_cases_remaining_error_tree_nested_locals, "line_932");
// pascal-reference-boundaries.test.ts:982
case!(fork_cases_remaining_forward_nested_routine, "line_983");

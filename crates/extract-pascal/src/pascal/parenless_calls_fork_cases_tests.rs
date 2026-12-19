// codechi:test zut
use super::fork_case_tests_support::compare;

macro_rules! case {
    ($test:ident, $file:literal) => {
        #[test]
        #[ignore = "reads fixtures from disk"]
        fn $test() {
            compare(include_str!(concat!("../../fixtures/fork_cases/parenless_calls/", $file, ".pas")),
                include_str!(concat!("../../fixtures/fork_cases/parenless_calls/", $file, ".pas.fork.rows")));
        }
    };
}

// pascal-parenless-calls.test.ts:111
case!(fork_cases_remaining_issue_unit, "line_50");
// pascal-parenless-calls.test.ts:121
case!(fork_cases_remaining_bare_names, "line_122");
// pascal-parenless-calls.test.ts:176
case!(fork_cases_remaining_data_base, "line_177");
// pascal-parenless-calls.test.ts:176
case!(fork_cases_remaining_data_decoys, "line_193");
// pascal-parenless-calls.test.ts:176
case!(fork_cases_remaining_data_reads, "line_215");
// pascal-parenless-calls.test.ts:260
case!(fork_cases_remaining_ancestor_library, "line_261");
// pascal-parenless-calls.test.ts:260
case!(fork_cases_remaining_ancestor_other, "line_280");
// pascal-parenless-calls.test.ts:260
case!(fork_cases_remaining_ancestor_unused, "line_292");
// pascal-parenless-calls.test.ts:260
case!(fork_cases_remaining_ancestor_caller, "line_304");
// pascal-parenless-calls.test.ts:338
case!(fork_cases_remaining_receiver_chain, "line_340");
// pascal-parenless-calls.test.ts:402
case!(fork_cases_remaining_method_pointers, "line_403");
// pascal-parenless-calls.test.ts:486
case!(fork_cases_remaining_generic_method_class, "line_487");
// pascal-parenless-calls.test.ts:525
case!(fork_cases_remaining_event_and_c_function, "line_526");
// pascal-parenless-calls.test.ts:584
case!(fork_cases_remaining_forward_ancestor, "line_585");
// pascal-parenless-calls.test.ts:622
case!(fork_cases_remaining_initialization_finalization, "line_623");
// pascal-parenless-calls.test.ts:655
case!(fork_cases_remaining_assigned_names_helpers, "line_658");
// pascal-parenless-calls.test.ts:655
case!(fork_cases_remaining_assigned_names, "line_672");
// pascal-parenless-calls.test.ts:716
case!(fork_cases_remaining_locally_declared_names, "line_717");

// codechi:test zut
use super::fork_case_tests_support::{compare, compare_path};

macro_rules! case {
    ($(#[$attr:meta])* $test:ident, $file:literal) => {
        #[test]
        #[ignore = "reads fixtures from disk"]
        $(#[$attr])*
        fn $test() {
            compare(include_str!(concat!("../../fixtures/fork_cases/system_calls/", $file, ".pas")),
                include_str!(concat!("../../fixtures/fork_cases/system_calls/", $file, ".pas.fork.rows")));
        }
    };
}

// pascal-system-calls.test.ts:87
case!(fork_cases_remaining_system_decoy_library, "line_54");
// pascal-system-calls.test.ts:87
case!(fork_cases_remaining_system_intrinsics, "line_88");
// pascal-system-calls.test.ts:121
case!(fork_cases_remaining_system_and_data_receivers, "line_122");
// pascal-system-calls.test.ts:155
case!(fork_cases_remaining_shadowed_system_names, "line_156");
// pascal-system-calls.test.ts:197
case!(fork_cases_remaining_conditional_standin_library, "line_198");
// pascal-system-calls.test.ts:197
case!(fork_cases_remaining_conditional_standin_caller, "line_222");
// pascal-system-calls.test.ts:251
case!(fork_cases_remaining_ancestor_alias_base, "line_252");
// pascal-system-calls.test.ts:251
case!(fork_cases_remaining_ancestor_alias_caller, "line_273");
// pascal-system-calls.test.ts:307
case!(fork_cases_remaining_routine_field_library, "line_308");
// pascal-system-calls.test.ts:307
case!(fork_cases_remaining_routine_field_caller, "line_333");
// pascal-system-calls.test.ts:385
case!(fork_cases_remaining_routine_local_library, "line_386");
// pascal-system-calls.test.ts:385
case!(fork_cases_remaining_routine_local_caller, "line_400");
// pascal-system-calls.test.ts:439
case!(fork_cases_remaining_routine_type_aliases, "line_440");
// pascal-system-calls.test.ts:485
case!(fork_cases_remaining_lost_unit_header, "line_488");
// pascal-system-calls.test.ts:485
case!(fork_cases_remaining_lost_unit_header_caller, "line_511");
// pascal-system-calls.test.ts:535
case!(fork_cases_remaining_include_hash, "line_536");
// pascal-system-calls.test.ts:535
case!(fork_cases_remaining_include_owner, "line_550");
// pascal-system-calls.test.ts:535
case!(fork_cases_remaining_include_extra, "line_570");
// pascal-system-calls.test.ts:535
#[test]
#[ignore = "reads fixtures from disk"]
fn fork_cases_remaining_include_fragment() {
    compare_path("Os.windows.inc", include_str!("../../fixtures/fork_cases/system_calls/line_582.pas"),
        include_str!("../../fixtures/fork_cases/system_calls/line_582.pas.fork.rows"));
}
// pascal-system-calls.test.ts:606
case!(fork_cases_remaining_lost_class_member, "line_610");
// pascal-system-calls.test.ts:606
case!(fork_cases_remaining_lost_class_member_caller, "line_636");
// pascal-system-calls.test.ts:661
case!(fork_cases_remaining_with_body_call, "line_662");
// pascal-system-calls.test.ts:700
case!(fork_cases_remaining_callable_data_library, "line_701");
// pascal-system-calls.test.ts:700
case!(fork_cases_remaining_callable_data_caller, "line_717");

// codechi:test zut
use super::fork_case_tests_support::compare;

macro_rules! case {
    ($test:ident, $file:literal) => {
        #[test]
        #[ignore = "reads fixtures from disk"]
        fn $test() {
            compare(include_str!(concat!("../../fixtures/fork_cases/nested_routines/", $file, ".pas")),
                include_str!(concat!("../../fixtures/fork_cases/nested_routines/", $file, ".pas.fork.rows")));
        }
    };
}

// pascal-nested-routines.test.ts:104
case!(fork_cases_remaining_nested_library, "lib");
// pascal-nested-routines.test.ts:104
case!(fork_cases_remaining_nested_own_caller, "host_105");
// pascal-nested-routines.test.ts:131
case!(fork_cases_remaining_nested_levels, "host_132");
// pascal-nested-routines.test.ts:175
case!(fork_cases_remaining_nested_scope, "host_176");
// pascal-nested-routines.test.ts:216
case!(fork_cases_remaining_later_sibling, "host_217");
// pascal-nested-routines.test.ts:216
case!(fork_cases_remaining_other_unit, "other");
// pascal-nested-routines.test.ts:257
case!(fork_cases_remaining_class_and_outer_locals, "host_258");
// pascal-nested-routines.test.ts:291
case!(fork_cases_remaining_broken_script_library, "broken_lib");
// pascal-nested-routines.test.ts:291
#[test]
#[ignore = "reads fixtures from disk"]
fn fork_cases_remaining_broken_script() {
    compare(include_str!("../../fixtures/fork_cases/nested_routines/broken_script.pas"),
        include_str!("../../fixtures/fork_cases/nested_routines/broken_script.pas.fork.rows"));
}
// pascal-nested-routines.test.ts:342
case!(fork_cases_remaining_nested_result_name, "host_343");
// pascal-nested-routines.test.ts:364
case!(fork_cases_remaining_nested_constant_reads, "values");

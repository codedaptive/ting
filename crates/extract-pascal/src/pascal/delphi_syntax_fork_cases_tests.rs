// codechi:test zut
use super::fork_case_tests_support::compare;

macro_rules! case {
    ($test:ident, $file:literal) => {
        #[test]
        #[ignore = "reads fixtures from disk"]
        fn $test() {
            compare(include_str!(concat!("../../fixtures/fork_cases/delphi_syntax/", $file, ".pas")),
                include_str!(concat!("../../fixtures/fork_cases/delphi_syntax/", $file, ".pas.fork.rows")));
        }
    };
}

// pascal-delphi-syntax.test.ts:378
case!(fork_cases_remaining_republished_properties, "overrides");
// pascal-delphi-syntax.test.ts:389
case!(fork_cases_remaining_conditional_headers, "headers");
// pascal-delphi-syntax.test.ts:389
case!(fork_cases_remaining_alternative_begins, "begins");
// pascal-delphi-syntax.test.ts:389
case!(fork_cases_remaining_assembler_bodies, "assembler");
// pascal-delphi-syntax.test.ts:395
case!(fork_cases_remaining_reraises, "reraises");
// pascal-delphi-syntax.test.ts:395
case!(fork_cases_remaining_labels, "labels");
// pascal-delphi-syntax.test.ts:400
case!(fork_cases_remaining_anonymous_records, "records");
// pascal-delphi-syntax.test.ts:412
case!(fork_cases_remaining_conditional_statements, "alternatives");
// pascal-delphi-syntax.test.ts:488
case!(fork_cases_remaining_index_lib, "lib");
// pascal-delphi-syntax.test.ts:488
case!(fork_cases_remaining_index_headers, "headers_with_lib");

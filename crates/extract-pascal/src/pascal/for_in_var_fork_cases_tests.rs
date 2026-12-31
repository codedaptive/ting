// codechi:test zut
use super::fork_case_tests_support::compare;

// pascal-for-in-var.test.ts:98
#[test]
#[ignore = "reads fixtures from disk"]
fn fork_cases_inline_and_declared_loop_variables() {
    compare(include_str!("../../fixtures/fork_cases/for_in_var/loop.pas"),
        include_str!("../../fixtures/fork_cases/for_in_var/loop.pas.fork.rows"));
}

// pascal-for-in-var.test.ts:109
#[test]
#[ignore = "reads fixtures from disk"]
fn fork_cases_typed_loop_variable() {
    compare(include_str!("../../fixtures/fork_cases/for_in_var/typed.pas"),
        include_str!("../../fixtures/fork_cases/for_in_var/typed.pas.fork.rows"));
}

// pascal-for-in-var.test.ts:151
#[test]
#[ignore = "reads fixtures from disk"]
fn fork_cases_generic_and_anonymous_method_loops() {
    compare(include_str!("../../fixtures/fork_cases/for_in_var/generic.pas"),
        include_str!("../../fixtures/fork_cases/for_in_var/generic.pas.fork.rows"));
}

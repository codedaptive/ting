// codechi:test zut
use super::fork_case_tests_support::compare;

// pascal-chained-calls.test.ts:120
#[test]
#[ignore = "reads fixtures from disk"]
fn fork_cases_receiver_and_argument_calls() {
    compare(include_str!("../../fixtures/fork_cases/chained_calls/receiver.pas"),
        include_str!("../../fixtures/fork_cases/chained_calls/receiver.pas.fork.rows"));
}

// pascal-chained-calls.test.ts:138
#[test]
#[ignore = "reads fixtures from disk"]
fn fork_cases_parenthesized_calls_in_every_context() {
    compare(include_str!("../../fixtures/fork_cases/chained_calls/every_context.pas"),
        include_str!("../../fixtures/fork_cases/chained_calls/every_context.pas.fork.rows"));
}

// pascal-chained-calls.test.ts:173
#[test]
#[ignore = "reads fixtures from disk"]
fn fork_cases_fluent_chain_links() {
    compare(include_str!("../../fixtures/fork_cases/chained_calls/fluent.pas"),
        include_str!("../../fixtures/fork_cases/chained_calls/fluent.pas.fork.rows"));
}

// pascal-chained-calls.test.ts:204
#[test]
#[ignore = "reads fixtures from disk"]
fn fork_cases_factory_chain() {
    compare(include_str!("../../fixtures/fork_cases/chained_calls/factory.pas"),
        include_str!("../../fixtures/fork_cases/chained_calls/factory.pas.fork.rows"));
}

// pascal-chained-calls.test.ts:240
#[test]
#[ignore = "reads fixtures from disk"]
fn fork_cases_typecast_receiver() {
    compare(include_str!("../../fixtures/fork_cases/chained_calls/typecast.pas"),
        include_str!("../../fixtures/fork_cases/chained_calls/typecast.pas.fork.rows"));
}

// pascal-chained-calls.test.ts:307
#[test]
#[ignore = "reads fixtures from disk"]
fn fork_cases_callback_argument() {
    compare(include_str!("../../fixtures/fork_cases/chained_calls/callback.pas"),
        include_str!("../../fixtures/fork_cases/chained_calls/callback.pas.fork.rows"));
}

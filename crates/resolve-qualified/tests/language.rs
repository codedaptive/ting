use resolve_language_api::contracts;
use shared_model::Language;

#[test]
fn language_contract() {
    contracts::check(&resolve_qualified::ErlangResolver, &[Language::Erlang]);
}

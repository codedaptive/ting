use resolve_language_api::contracts;
use shared_model::Language;

#[test]
fn language_contract() {
    contracts::check(&resolve_qualified::ErlangResolver, &[Language::Erlang], resolve_context_memory::graph);
}

#[test]
fn fuzzy_names_contract() {
    contracts::check(&resolve_qualified::FuzzyNames, &[Language::Cfquery, Language::Cobol], resolve_context_memory::graph);
}

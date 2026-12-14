use resolve_language_api::contracts;
use shared_model::Language;

#[test]
fn language_contract() {
    contracts::check(&resolve_go_calls::GoResolver { go: &Default::default() }, &[Language::Go], resolve_context_memory::graph);
}

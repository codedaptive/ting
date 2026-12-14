use resolve_language_api::contracts;
use shared_model::Language;

#[test]
fn language_contract() {
    contracts::check(&resolve_language_fake::LocalNames(Language::Unknown), &[Language::Unknown], resolve_context_memory::graph);
}

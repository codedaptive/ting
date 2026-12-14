use resolve_language_api::contracts;
use shared_model::Language;

#[test]
fn language_contract() {
    contracts::check(&resolve_pascal_calls::PascalResolver, &[Language::Pascal], resolve_context_memory::graph);
}

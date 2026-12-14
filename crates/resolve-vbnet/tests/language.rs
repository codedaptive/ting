use resolve_language_api::contracts;
use shared_model::Language;

#[test]
fn language_contract() {
    contracts::check(&resolve_vbnet::VbResolver, &[Language::Vbnet], resolve_context_memory::graph);
}

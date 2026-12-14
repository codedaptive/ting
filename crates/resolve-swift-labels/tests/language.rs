use resolve_language_api::contracts;
use shared_model::Language;

#[test]
fn language_contract() {
    contracts::check(&resolve_swift_labels::SwiftResolver(&Default::default()), &[Language::Swift], resolve_context_memory::graph);
}

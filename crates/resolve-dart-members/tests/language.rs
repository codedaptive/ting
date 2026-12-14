use resolve_language_api::contracts;
use shared_model::Language;

#[test]
fn language_contract() {
    contracts::check(&resolve_dart_members::DartResolver { exact: &Default::default() }, &[Language::Dart], resolve_context_memory::graph);
}

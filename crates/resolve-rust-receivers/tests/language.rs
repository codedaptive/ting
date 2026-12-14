use resolve_language_api::contracts;
use shared_model::Language;

#[test]
fn language_contract() {
    contracts::check(&resolve_rust_receivers::RustResolver { swift: &Default::default(), rust: &Default::default() }, &[Language::Rust], resolve_context_memory::graph);
}

use resolve_language_api::contracts;
use shared_model::Language;

#[test]
fn language_contract() {
    contracts::check(&resolve_php_receiver::PhpResolver { exact: &Default::default(), swift: &Default::default() }, &[Language::Php], resolve_context_memory::graph);
}

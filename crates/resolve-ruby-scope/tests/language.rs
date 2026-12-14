use resolve_language_api::contracts;
use shared_model::Language;

#[test]
fn language_contract() {
    contracts::check(&resolve_ruby_scope::RubyResolver { memo: &Default::default() }, &[Language::Ruby], resolve_context_memory::graph);
}

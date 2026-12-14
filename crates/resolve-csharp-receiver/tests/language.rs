use resolve_language_api::contracts;
use shared_model::Language;

#[test]
fn language_contract() {
    contracts::check(&resolve_csharp_receiver::CsharpResolver { swift: &Default::default(), exact: &Default::default() }, &[Language::Csharp, Language::Razor], resolve_context_memory::graph);
}

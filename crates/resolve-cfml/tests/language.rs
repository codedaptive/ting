use resolve_language_api::contracts;
use shared_model::Language;

#[test]
fn language_contract() {
    contracts::check(&resolve_cfml::CfmlResolver(&Default::default()), &[Language::Cfml, Language::Cfscript], resolve_context_memory::graph);
}

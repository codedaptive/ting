use resolve_language_api::contracts;
use shared_model::Language;

#[test]
fn language_contract() {
    contracts::check(&resolve_objc::ObjcResolver { swift: &Default::default() }, &[Language::Objc], resolve_context_memory::graph);
}

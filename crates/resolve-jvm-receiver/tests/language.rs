use resolve_language_api::contracts;
use shared_model::Language;

#[test]
fn language_contract() {
    contracts::check(&resolve_jvm_receiver::JvmResolver { exact: &Default::default(), swift: &Default::default() }, &[Language::Java, Language::Kotlin, Language::Scala], resolve_context_memory::graph);
}

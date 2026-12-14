use resolve_language_api::contracts;
use shared_model::Language;

#[test]
fn language_contract() {
    contracts::check(&resolve_python_attributes::PythonResolver { exact: &Default::default(), swift: &Default::default() }, &[Language::Python], resolve_context_memory::graph);
}

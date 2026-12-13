use resolve_language_api::contracts;
use shared_model::Language;

#[test]
fn language_contract() {
    contracts::check(&resolve_language_fake::LocalNames(Language::Java), &[Language::Java]);
}

use extract_base_context::{contracts::language, LanguageExtractor};
use extract_probes::memory_walk;
use shared_model::Language;

#[test]
fn terraform_grammar() {
    let adapter = extract_terraform::TerraformExtractor;
    assert_eq!(adapter.name_field(), "");
    language(
        &adapter, Language::Terraform, "a.tf",
        "variable \"region\" {\n  default = \"west\"\n}\n", memory_walk,
    );
}

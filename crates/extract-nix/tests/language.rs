use extract_base_context::{contracts::language, LanguageExtractor};
use extract_probes::memory_walk;
use shared_model::Language;

#[test]
fn nix_grammar() {
    let adapter = extract_nix::NixExtractor;
    assert_eq!(adapter.name_field(), "");
    language(
        &adapter, Language::Nix, "a.nix",
        "{ value = 1; }", memory_walk,
    );
}

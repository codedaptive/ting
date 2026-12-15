use extract_base_context::contracts::language;
use extract_probes::memory_walk;
use shared_model::Language;

#[test]
fn pascal_grammar() {
    language(
        &extract_pascal::PascalExtractor, Language::Pascal, "a.pas",
        "program A; begin end.", memory_walk,
    );
}

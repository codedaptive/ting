use extract_base_context::contracts::language;
use extract_probes::memory_walk;
use shared_model::Language;

#[test]
fn kotlin_grammar() {
    language(
        &extract_preparse_kotlin::KotlinExtractor, Language::Kotlin, "a.kt",
        "fun run(): Int = 1\n", memory_walk,
    );
}

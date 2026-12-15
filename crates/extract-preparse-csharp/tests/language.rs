use extract_base_context::contracts::language;
use extract_probes::memory_walk;
use shared_model::Language;

#[test]
fn csharp_grammar() {
    language(
        &extract_preparse_csharp::CsharpExtractor, Language::Csharp, "a.cs",
        "class Box { public int Size() { return 1; } }", memory_walk,
    );
}

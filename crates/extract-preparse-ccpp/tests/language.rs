use extract_base_context::contracts::language;
use extract_probes::memory_walk;
use shared_model::Language;

#[test]
fn c_grammar() {
    language(
        &extract_preparse_ccpp::CExtractor, Language::C, "a.c",
        "int run(void) { return 1; }", memory_walk,
    );
}

#[test]
fn cpp_grammar() {
    language(
        &extract_preparse_ccpp::CppExtractor, Language::Cpp, "a.cpp",
        "class Box { public: int size(); };", memory_walk,
    );
}

use resolve_base_model::types::same_ranking_language;
use ::shared_model::Language::*;

#[test]
fn zut_cpp_ranking_language_truth_table() {
    for language in [C, Cpp, Objc, Swift, Rust, Python, Unknown] {
        assert!(same_ranking_language(language, language));
    }
    for (a, b) in [(C, Cpp), (Cpp, Objc), (Objc, C)] {
        assert!(same_ranking_language(a, b));
        assert!(same_ranking_language(b, a));
    }
    for (a, b) in [(Objc, Swift), (C, Rust)] {
        assert!(!same_ranking_language(a, b));
        assert!(!same_ranking_language(b, a));
    }
}

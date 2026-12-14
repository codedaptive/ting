use resolve_cpp_receiver::CppResolver;
use resolve_cpp_using::CppDeclaredMemos;
use resolve_language_api::contracts;
use shared_model::Language;

#[test]
fn language_contract() {
    let rule = CppResolver(CppDeclaredMemos {
        templates: &Default::default(),
        usings: &Default::default(),
        bases: &Default::default(),
        renames: &Default::default(),
        includers: &Default::default(),
        macros: &Default::default(),
        imports: &Default::default(),
    });
    contracts::check(&rule, &[Language::C, Language::Cpp], resolve_context_memory::graph);
}

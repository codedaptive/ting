use extract_erlang::erlang::ErlangExtractor;
use extract_base_context::contracts::language;
use extract_probes::memory_walk;
use shared_model::Language;

#[test]
fn erlang_grammar() {
    language(&ErlangExtractor::default(), Language::Erlang, "a.erl", "-module(a).\nf() -> ok.\n", memory_walk);
}

use extract_base_context::contracts::language;
use extract_probes::memory_walk;
use shared_model::Language;

#[test]
fn vbnet_grammar() {
    language(
        &extract_vbnet::VbnetExtractor, Language::Vbnet, "a.vb",
        "Public Class Invoice\nEnd Class\n", memory_walk,
    );
}

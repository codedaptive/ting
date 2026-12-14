use extract_arkts::arkts::ArktsExtractor;
use extract_base_context::contracts::language;
use extract_probes::memory_walk;
use shared_model::Language;

#[test]
fn arkts_grammar() {
    language(&ArktsExtractor::default(), Language::Arkts, "a.ets", "@Component struct View { build() {} }", memory_walk);
}

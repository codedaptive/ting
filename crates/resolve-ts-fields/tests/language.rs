use resolve_language_api::contracts;
use shared_model::Language;

#[test]
fn language_contract() {
    contracts::check(&resolve_ts_fields::ScriptResolver { exact: &Default::default(), swift: &Default::default(), imports: &Default::default() }, &[Language::Typescript, Language::Javascript, Language::Tsx, Language::Jsx, Language::Arkts, Language::Vue, Language::Svelte, Language::Astro], resolve_context_memory::graph);
}

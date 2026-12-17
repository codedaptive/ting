//! The single-file components `extract_markup_file` handles (Vue, Svelte, Astro, Razor), on the files under
//! `fixtures/markup/sfc/`: the sources the fork's tests (f2b04c92) write inline, in `extraction.test.ts`,
//! `sfc-component-owns-script.test.ts`, `vue-tsx-script.test.ts`, `vue-options-api.test.ts`,
//! `vue-template-calls.test.ts`, `sfc-private-declarations.test.ts` and `astro-component-markup-only.test.ts`, and
//! under `edge/` texts written here for what those tests leave open (UTF-16 offsets, runes, Blazor directives, a
//! script and a Razor block the kernel declines, Options API shapes, an Astro file with a blank first line). Each
//! extracts with its path under `sfc/` to the golden under `golden/markup/sfc/`, which is this crate's own output.
//! The fork's tests pin parts of it; the unit tests in `crates/extract/src/sfc` check those, and the tests below a few
//! through this surface.

use std::path::PathBuf;

use extract_markup::extract_markup_file;
use ::shared_model::ExtractionResult;
use ::shared_model::Language;

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extract-golden/tests/extract/fixtures/markup/sfc")
}

fn language_of(fixture: &str) -> Language {
    match fixture.rsplit('.').next() {
        Some("vue") => Language::Vue,
        Some("svelte") => Language::Svelte,
        Some("astro") => Language::Astro,
        Some("razor" | "cshtml") => Language::Razor,
        _ => panic!("{fixture}: not a component file"),
    }
}

fn extract(fixture: &str) -> ExtractionResult {
    let content = std::fs::read_to_string(fixtures_dir().join(fixture)).expect("fixture");
    extract_markup_file(fixture, &content, language_of(fixture)).unwrap_or_else(|e| panic!("{fixture}: {e}"))
}

fn golden(fixture: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../extract-golden/tests/extract/golden/markup/sfc/{fixture}.json"))
}

#[test]
fn every_sfc_fixture_matches_its_golden() {
    let all = super::fixtures(&fixtures_dir());
    assert!(all.len() >= 60, "{} fixtures", all.len());
    for fixture in all {
        let result = extract(&fixture);
        let text = std::fs::read_to_string(golden(&fixture)).unwrap_or_else(|e| panic!("{fixture} golden: {e}"));
        let want: serde_json::Value = serde_json::from_str(&text).expect("golden JSON");
        assert!(extract_golden::matches(&result, &want), "{fixture} differs from its golden");
    }
}

#[test]
fn a_block_the_kernel_declines_gives_a_warning_and_the_rest_still_extracts() {
    let result = extract("edge/deferred.vue");
    assert_eq!(result.errors.len(), 1);
    assert!(result.errors[0].message.contains("typescript script block"), "{}", result.errors[0].message);
    assert!(result.unresolved_references.iter().any(|r| r.reference_name == "ok"));
    let razor = extract("edge/Markup.razor");
    assert_eq!(razor.errors.iter().map(|e| e.line).collect::<Vec<_>>(), [Some(3)], "the @{{ }} block's line");
    assert!(razor.unresolved_references.iter().any(|r| r.reference_name == "OrderService"), "the @code block still extracts");
}

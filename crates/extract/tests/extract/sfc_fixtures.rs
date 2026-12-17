// codechi:test rit
//! The single-file components `extract_markup_file` handles (Vue, Svelte, Astro, Razor), on the files under
//! `fixtures/markup/sfc/`: the sources the fork's tests (f2b04c92) write inline, in `extraction.test.ts`,
//! `sfc-component-owns-script.test.ts`, `vue-tsx-script.test.ts`, `vue-options-api.test.ts`,
//! `vue-template-calls.test.ts`, `sfc-private-declarations.test.ts` and `astro-component-markup-only.test.ts`, and
//! under `edge/` texts written here for what those tests leave open (UTF-16 offsets, runes, Blazor directives, a
//! script and a Razor block the kernel declines, Options API shapes, an Astro file with a blank first line). Each
//! extracts with its path under `sfc/` to the golden under `golden/markup/sfc/`, which is this crate's own output.
//! The fork's tests pin parts of it; the unit tests in `crates/extract/src/sfc` check those, and the tests below a few
//! through this surface.

use std::path::{Path, PathBuf};

use crate::golden_case::{canon, golden_path};
use ::extract::extract_markup_file;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/extract/fixtures/markup/sfc")
}

/// Every fixture under `sfc/`, as its path relative to it, sorted.
fn fixtures() -> Vec<String> {
    fn walk(dir: &Path, base: &Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).expect("fixture dir").map(|e| e.expect("entry").path()) {
            if entry.is_dir() {
                walk(&entry, base, out);
            } else {
                out.push(entry.strip_prefix(base).expect("under base").to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let mut out = Vec::new();
    walk(&fixtures_dir(), &fixtures_dir(), &mut out);
    out.sort();
    out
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
    golden_path(&format!("markup/sfc/{fixture}"))
}

#[test]
fn every_sfc_fixture_matches_its_golden() {
    let all = fixtures();
    assert!(all.len() >= 60, "{} fixtures", all.len());
    for fixture in all {
        let got = canon(&extract(&fixture));
        let text = std::fs::read_to_string(golden(&fixture)).unwrap_or_else(|e| panic!("{fixture} golden: {e}"));
        let want: serde_json::Value = serde_json::from_str(&text).expect("golden JSON");
        assert_eq!(got, want, "{fixture} differs from its golden");
    }
}

#[test]
fn every_component_file_but_razor_is_a_file_holding_its_component() {
    for fixture in fixtures() {
        let result = extract(&fixture);
        let component = result.nodes.iter().find(|n| n.kind == NodeKind::Component).unwrap_or_else(|| panic!("{fixture}"));
        assert!(result.nodes.iter().all(|n| n.file_path == fixture && n.language == language_of(&fixture)), "{fixture}");
        if language_of(&fixture) == Language::Razor {
            assert_eq!(result.nodes.len(), 1, "{fixture}: a Razor file gives its component node alone");
            continue;
        }
        assert_eq!(result.nodes[0].id, format!("file:{fixture}"));
        let holds = |e: &&::shared::Edge| e.kind == EdgeKind::Contains && e.target == component.id;
        assert_eq!(result.edges.iter().filter(holds).map(|e| e.source.as_str()).collect::<Vec<_>>(), [result.nodes[0].id.as_str()]);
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

#[test]
fn the_fork_s_razor_cases_name_their_types() {
    let names = |fixture: &str| -> Vec<String> { extract(fixture).unresolved_references.into_iter().map(|r| r.reference_name).collect() };
    assert_eq!(names("razor/Views/Login.cshtml"), ["LoginViewModel"]);
    assert_eq!(names("razor/Index.razor"), ["ToastComponent"]);
    assert!(names("razor/List.razor").contains(&"CatalogService".to_string()));
}

/// Rewrites the SFC goldens from the current extraction. Run on purpose only, after checking that a change in the
/// output is intended: `make zone-test-one DIR=crates/extract/tests/extract CARGO_TEST_ARGS="write_sfc_goldens -- --ignored"`.
#[test]
#[ignore]
fn write_sfc_goldens() {
    for fixture in fixtures() {
        let text = serde_json::to_string_pretty(&canon(&extract(&fixture))).expect("JSON") + "\n";
        let path = golden(&fixture);
        std::fs::create_dir_all(path.parent().expect("golden dir")).expect("golden dir");
        std::fs::write(path, text).expect("write golden");
    }
}

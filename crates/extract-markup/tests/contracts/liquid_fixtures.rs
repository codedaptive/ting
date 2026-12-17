//! Liquid through `extract_markup_file`, on the files under `fixtures/markup/liquid/`: the templates and Shopify JSON
//! templates the fork's `__tests__/extraction.test.ts` (f2b04c92) writes inline, here as files at the paths those
//! tests give them (a `.json` path is a JSON template), and under `edge/` texts written here for what those tests
//! leave open (UTF-16 offsets, U+00A0, an unclosed `raw`, schema names that are not plain strings, whitespace
//! control, and JSON the fork's npm `jsonc-parser` reads differently from the `jsonc-parser` crate: a lone surrogate
//! escape, a raw tab in a string, U+00A0 between tokens, nesting deeper than 512). Each extracts with its path under
//! `liquid/` to the golden under `golden/markup/liquid/`, which is this crate's own output. The goldens were compared
//! with the fork's `LiquidExtractor` for the same text and path; `sections/card-captures.liquid` also includes the
//! `ghost-name` node and edge expected from fork 4fdda779. Two places a Rust `String` cannot follow are
//! `edge/schemas.liquid`, where the fork's node name is the number `5` and
//! ours the string `"5"`, and `edge/templates/lone-surrogate.json`, where the fork keeps the lone surrogate in the
//! reference name and ours has U+FFFD.

use std::path::PathBuf;

use extract_markup::extract_markup_file;
use ::shared_model::ExtractionResult;
use ::shared_model::Language;
use ::shared_model::NodeKind;

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extract-golden/tests/extract/fixtures/markup/liquid")
}

fn extract(fixture: &str) -> ExtractionResult {
    let content = std::fs::read_to_string(fixtures_dir().join(fixture)).expect("fixture");
    extract_markup_file(fixture, &content, Language::Liquid).unwrap_or_else(|e| panic!("{fixture}: {e}"))
}

fn golden(fixture: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../extract-golden/tests/extract/golden/markup/liquid/{fixture}.json"))
}

#[test]
fn every_liquid_fixture_matches_its_golden() {
    let all = super::fixtures(&fixtures_dir());
    assert!(all.len() >= 28, "{} fixtures", all.len());
    for fixture in all {
        let result = extract(&fixture);
        assert_eq!(result.nodes[0].kind, NodeKind::File, "{fixture}");
        assert!(result.nodes.iter().all(|n| n.file_path == fixture && n.language == Language::Liquid), "{fixture}");
        let text = std::fs::read_to_string(golden(&fixture)).unwrap_or_else(|e| panic!("{fixture} golden: {e}"));
        let want: serde_json::Value = serde_json::from_str(&text).expect("golden JSON");
        assert!(extract_golden::matches(&result, &want), "{fixture} differs from its golden");
    }
}

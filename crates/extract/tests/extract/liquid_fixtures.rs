// codechi:test rit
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

use std::path::{Path, PathBuf};

use crate::golden_case::{canon, golden_path};
use ::extract::extract_markup_file;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/extract/fixtures/markup/liquid")
}

/// Every fixture under `liquid/`, as its path relative to it, sorted.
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

fn extract(fixture: &str) -> ExtractionResult {
    let content = std::fs::read_to_string(fixtures_dir().join(fixture)).expect("fixture");
    extract_markup_file(fixture, &content, Language::Liquid).unwrap_or_else(|e| panic!("{fixture}: {e}"))
}

fn golden(fixture: &str) -> PathBuf {
    golden_path(&format!("markup/liquid/{fixture}"))
}

fn ref_names(fixture: &str) -> Vec<String> {
    extract(fixture).unresolved_references.into_iter().map(|r| r.reference_name).collect()
}

#[test]
fn every_liquid_fixture_matches_its_golden() {
    let all = fixtures();
    assert!(all.len() >= 28, "{} fixtures", all.len());
    for fixture in all {
        let result = extract(&fixture);
        assert_eq!(result.nodes[0].kind, NodeKind::File, "{fixture}");
        assert!(result.nodes.iter().all(|n| n.file_path == fixture && n.language == Language::Liquid), "{fixture}");
        let text = std::fs::read_to_string(golden(&fixture)).unwrap_or_else(|e| panic!("{fixture} golden: {e}"));
        let want: serde_json::Value = serde_json::from_str(&text).expect("golden JSON");
        assert_eq!(canon(&result), want, "{fixture} differs from its golden");
    }
}

#[test]
fn a_layout_links_its_block_snippets_and_sections_but_not_commented_ones() {
    assert_eq!(ref_names("layout/theme.liquid"), ["snippets/card.liquid", "snippets/legacy.liquid", "sections/footer.liquid"]);
    let result = extract("_includes/card.liquid");
    let vars: Vec<(&str, u32)> =
        result.nodes.iter().filter(|n| n.kind == NodeKind::Variable).map(|n| (n.name.as_str(), n.start_line)).collect();
    assert_eq!(vars, [("existing", 1), ("captured", 2), ("bare_capture", 4)]);
}

#[test]
fn json_templates_list_their_sections_once_each() {
    assert_eq!(ref_names("templates/product.json"), ["sections/main-product.liquid"]);
    assert_eq!(ref_names("templates/customers/login.json"), ["sections/main-login.liquid"]);
    assert_eq!(ref_names("sections/header-group.json"), ["sections/announcement-bar.liquid", "sections/header.liquid"]);
    assert_eq!(ref_names("templates/trailing.json"), ["sections/main-product.liquid", "sections/hero.liquid"]);
    for broken in ["templates/missing-brace.json", "templates/unclosed-comment.json", "templates/missing-comma.json"] {
        assert!(ref_names(broken).is_empty(), "{broken}");
    }
}

#[test]
fn json_the_crate_would_read_differently_reads_as_the_fork_reads_it() {
    // The npm reader accepts a lone surrogate escape and nesting past 512, and rejects a raw tab in a string and
    // U+00A0 between tokens; `jsonc_crate_comparison` shows the crate answering the other way on each.
    assert_eq!(ref_names("edge/templates/lone-surrogate.json"), ["sections/x\u{fffd}.liquid", "sections/y.liquid"]);
    assert_eq!(ref_names("edge/templates/deep.json"), ["sections/deep.liquid"]);
    assert!(ref_names("edge/templates/raw-tab.json").is_empty());
    assert!(ref_names("edge/templates/nbsp.json").is_empty());
}

/// Rewrites every golden from the current output. Run it by hand, and only when a change of output is intended:
/// `make zone-test-one DIR=crates/extract/tests/extract CARGO_TEST_ARGS="write_liquid_goldens -- --ignored"`.
#[test]
#[ignore]
fn write_liquid_goldens() {
    for fixture in fixtures() {
        let text = serde_json::to_string_pretty(&canon(&extract(&fixture))).expect("JSON") + "\n";
        let path = golden(&fixture);
        std::fs::create_dir_all(path.parent().expect("golden dir")).expect("golden dir");
        std::fs::write(path, text).expect("write golden");
    }
}

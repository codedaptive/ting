//! The languages `extract_markup_file` handles, on files taken from the fork's tests (f2b04c92): the XML mappers and
//! plain XML of `__tests__/frameworks-integration.test.ts` and `android-res-exclusion.test.ts`, and the yaml, twig
//! and properties files of `extraction.test.ts`, written there inline and here under `fixtures/markup/`. The XML
//! goldens are this crate's own output; the fork's tests pin only parts of it.
//! `EDGE_CASES` are texts written here, not taken from the fork.

use std::path::PathBuf;

use extract_markup::extract_markup_file;
use ::shared_model::FILE_LEVEL_LANGUAGES;
use ::shared_model::ExtractionResult;
use ::shared_model::Language;

/// The XML fixtures under `fixtures/markup/`, each with a golden under `golden/markup/`.
const XML_CASES: [&str; 7] =
    ["UserDAOMapper.xml", "Account.xml", "LegacyDao.xml", "VendorMapper.xml", "FooMapper.xml", "pom.xml", "log4j.xml"];

/// Texts written here for what the fork's tests leave open: offsets in UTF-16 units after non-ASCII text and a CRLF,
/// elements without a closing tag, a self-closed statement, a statement without an id, namespace-less and dotted ids
/// and refids, a namespace-less `<mapper>` before a `<sqlMap>`, a CDATA body, spaces and U+00A0 in tags and bodies,
/// and the 200-unit docstring cut. Their goldens are this crate's output; when written, each was compared with what
/// the fork's `MyBatisExtractor` (f2b04c92) gives for the same text and path, and they were the same.
const EDGE_CASES: [&str; 10] = [
    "edge/cdata.xml",
    "edge/lastline.xml",
    "edge/long.xml",
    "edge/mapperNoNs.xml",
    "edge/noid.xml",
    "edge/nsless.xml",
    "edge/selfclose.xml",
    "edge/unclosed.xml",
    "edge/utf16.xml",
    "edge/ws.xml",
];

/// The file-level fixtures, one per language in `FILE_LEVEL_LANGUAGES`.
const FILE_LEVEL_CASES: [(Language, &str); 3] =
    [(Language::Yaml, "app.yaml"), (Language::Twig, "view.twig"), (Language::Properties, "application.properties")];

fn extract(language: Language, fixture: &str) -> ExtractionResult {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extract-golden/tests/extract/fixtures/markup").join(fixture);
    let content = std::fs::read_to_string(path).expect("fixture");
    extract_markup_file(fixture, &content, language).unwrap_or_else(|e| panic!("{fixture}: {e}"))
}

fn golden(fixture: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../extract-golden/tests/extract/golden/markup/{fixture}.json"))
}

#[test]
fn every_xml_fixture_matches_its_golden() {
    for fixture in XML_CASES.into_iter().chain(EDGE_CASES) {
        let result = extract(Language::Xml, fixture);
        let text = std::fs::read_to_string(golden(fixture)).unwrap_or_else(|e| panic!("{fixture} golden: {e}"));
        let want: serde_json::Value = serde_json::from_str(&text).expect("golden JSON");
        assert!(extract_golden::matches(&result, &want), "{fixture} differs from its golden");
    }
}

#[test]
fn file_level_fixtures_give_an_empty_result() {
    assert_eq!(FILE_LEVEL_CASES.map(|(l, _)| l), FILE_LEVEL_LANGUAGES);
    for (language, fixture) in FILE_LEVEL_CASES {
        assert_eq!(extract(language, fixture), ExtractionResult::default(), "{fixture}");
    }
}

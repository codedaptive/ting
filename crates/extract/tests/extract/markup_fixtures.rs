// codechi:test rit
//! The languages `extract_markup_file` handles, on files taken from the fork's tests (f2b04c92): the XML mappers and
//! plain XML of `__tests__/frameworks-integration.test.ts` and `android-res-exclusion.test.ts`, and the yaml, twig
//! and properties files of `extraction.test.ts`, written there inline and here under `fixtures/markup/`. The XML
//! goldens are this crate's own output; the fork's tests pin only parts of it, which the tests below check too.
//! `EDGE_CASES` are texts written here, not taken from the fork.

use std::path::PathBuf;

use crate::golden_case::{canon, golden_path};
use ::extract::extract_markup_file;
use ::extract_base::FILE_LEVEL_LANGUAGES;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;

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
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/extract/fixtures/markup").join(fixture);
    let content = std::fs::read_to_string(path).expect("fixture");
    extract_markup_file(fixture, &content, language).unwrap_or_else(|e| panic!("{fixture}: {e}"))
}

fn golden(fixture: &str) -> PathBuf {
    golden_path(&format!("markup/{fixture}"))
}

fn qnames(fixture: &str) -> Vec<String> {
    let result = extract(Language::Xml, fixture);
    result.nodes.into_iter().filter(|n| n.kind == NodeKind::Method).map(|n| n.qualified_name).collect()
}

#[test]
fn every_xml_fixture_matches_its_golden() {
    for fixture in XML_CASES.into_iter().chain(EDGE_CASES) {
        let got = canon(&extract(Language::Xml, fixture));
        let text = std::fs::read_to_string(golden(fixture)).unwrap_or_else(|e| panic!("{fixture} golden: {e}"));
        let want: serde_json::Value = serde_json::from_str(&text).expect("golden JSON");
        assert_eq!(got, want, "{fixture} differs from its golden");
    }
}

#[test]
fn a_mybatis_mapper_gives_namespace_qualified_statements_and_fragment_includes() {
    let result = extract(Language::Xml, "UserDAOMapper.xml");
    let methods: Vec<_> = result.nodes.iter().filter(|n| n.kind == NodeKind::Method).collect();
    let names: Vec<&str> = methods.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(names, ["userCols", "getById", "updateUser"]);
    assert!(methods.iter().all(|n| n.language == Language::Xml));
    assert_eq!(methods[1].qualified_name, "com.example.dao.UserDAOMapper::getById");
    let include = &result.unresolved_references[0];
    assert_eq!((include.from_node_id.as_str(), include.reference_name.as_str()), (methods[1].id.as_str(), "com.example.dao.UserDAOMapper::userCols"));
    assert_eq!(result.edges.len(), 3);
    assert!(result.edges.iter().all(|e| e.source == result.nodes[0].id && e.kind.as_str() == "contains"));
}

#[test]
fn ibatis_sql_maps_and_a_same_line_vendor_split_pair() {
    assert_eq!(qnames("Account.xml"), ["Account::cols", "Account::getById", "Account::insert"]);
    assert_eq!(extract(Language::Xml, "Account.xml").unresolved_references[0].reference_name, "Account::cols");
    assert_eq!(qnames("LegacyDao.xml"), ["LegacyDao::findAll"]);
    let vendor = extract(Language::Xml, "VendorMapper.xml");
    let ids: Vec<&str> = vendor.nodes.iter().filter(|n| n.name == "findUser").map(|n| n.id.as_str()).collect();
    assert_eq!(ids.len(), 2);
    assert_ne!(ids[0], ids[1]);
}

#[test]
fn a_mapper_has_more_than_its_file_node_and_plain_xml_has_only_that() {
    assert!(extract(Language::Xml, "FooMapper.xml").nodes.len() > 1);
    for fixture in ["pom.xml", "log4j.xml"] {
        let result = extract(Language::Xml, fixture);
        assert_eq!(result.nodes.len(), 1, "{fixture}");
        assert_eq!(result.nodes[0].kind, NodeKind::File);
    }
}

#[test]
fn file_level_fixtures_give_an_empty_result() {
    assert_eq!(FILE_LEVEL_CASES.map(|(l, _)| l), FILE_LEVEL_LANGUAGES);
    for (language, fixture) in FILE_LEVEL_CASES {
        assert_eq!(extract(language, fixture), ExtractionResult::default(), "{fixture}");
    }
}

/// Rewrites the XML goldens from the current extraction. Run on purpose only, after checking that a change in the
/// output is intended: `make zone-test-one DIR=crates/extract/tests/extract CARGO_TEST_ARGS="write_markup_goldens -- --ignored"`.
#[test]
#[ignore]
fn write_markup_goldens() {
    for fixture in XML_CASES.into_iter().chain(EDGE_CASES) {
        let text = serde_json::to_string_pretty(&canon(&extract(Language::Xml, fixture))).expect("JSON") + "\n";
        let path = golden(fixture);
        std::fs::create_dir_all(path.parent().expect("golden dir")).expect("golden dir");
        std::fs::write(path, text).expect("write golden");
    }
}

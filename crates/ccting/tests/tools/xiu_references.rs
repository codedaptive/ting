// codechi:test rit
use serde_json::{json, Value};
use ::tool_orphans::handlers::references::answer_references;

use crate::xiu_b_fixture::{answer, assert_files, repo};

macro_rules! type_use_references_rows {
    ($($name:ident: $metadata:expr => $count:expr),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let repo = crate::indexed_repo::IndexedRepo::new("type-use-references", &[
                ("src/target.rs", "pub fn target() -> u32 { 1 }\n"),
                ("src/caller.rs", "pub fn runner() {}\n"),
            ]);
            crate::tool_edge_marks::write_type_use(repo.root(), "runner", "target", $metadata);
            let args = json!({"symbol":"src/target.rs::target", "format":"json"});
            let result = answer(&repo, answer_references, args.clone());
            assert!(result["places"].as_array().unwrap().iter().any(|place| place["file"] == "src/caller.rs"), "{result}");
            let reasons = result["completeness"]["reasons"].as_array().unwrap();
            assert_eq!(reasons.iter().filter(|reason| reason["kind"] == "name-only").count(), $count, "{result}");
            let inline = answer(&repo, ::tool_orphans::handlers::inline_check::answer_inline_check, args);
            assert_eq!(inline["call_sites"], json!([]), "{inline}");
        }
    )+};
}

type_use_references_rows!(
    zit_type_use_references_fuzzy: json!({"resolvedBy":"fuzzy", "confidence":0.5, "typeQualified":true}) => 1,
    zit_type_use_references_plain: json!({"resolvedBy":"fuzzy", "confidence":0.5}) => 0,
);

fn check_references(id: &str, files: &[&str], expected: &[Value], no_place: (&str, u32)) {
    let repo = repo();
    let result = answer(&repo, answer_references, json!({"symbol": id, "format": "json"}));
    assert_eq!(result["id"], id);
    let places = result["places"].as_array().unwrap();
    for place in expected {
        assert!(places.contains(place), "missing {place} in {result}");
    }
    let (file, line) = no_place;
    assert!(!places.iter().any(|p| p["file"] == file && p["line"] == line), "{result}");
    let positions: Vec<_> = places.iter().map(|p| (p["file"].as_str().unwrap(), p["line"].as_u64().unwrap(), p["col"].as_u64().unwrap())).collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{result}");
    assert_files(&result, files);
    if id == "src/reach.rs::unused" {
        assert_eq!(places.len(), expected.len(), "{result}");
        assert_eq!(result["completeness"], json!({"complete":true,"reasons":[]}));
    }
    if id == "src/a.rs::helper" {
        let file = result["files"].as_array().unwrap().iter().find(|f| f["file"] == "src/a.rs").unwrap();
        assert_eq!(file["hash"], "a71b4e7011437e954f1cfc5443b63234e9ed04e5d54c5544ca44734131686b74");
    }
}

#[test]
fn zit_xiu_references_parse_failed_file() {
    let repo = repo();
    let store = ::store::Store::open_writer(&::store::location::database_path(repo.root())).unwrap();
    crate::tool_index_state::mark_parse_failure(&store, "src/a.rs", 1000, &[]);
    let result = answer(&repo, answer_references, json!({"symbol":"src/reach.rs::unused", "format":"json"}));
    assert_eq!(result["completeness"], json!({"complete":false,"reasons":[
        {"kind":"not-indexed","detail":"1 file not in the index"}
    ]}));
}

#[test]
fn zit_xiu_references_stale_file_omits_places() {
    let repo = repo();
    std::fs::write(repo.root().join("src/b.rs"), "use crate::a::helper as h;\n// moved\npub fn caller() { h(); }\n").unwrap();
    let result = answer(&repo, answer_references, json!({"symbol":"src/a.rs::helper", "format":"json"}));
    let files = result["files"].as_array().unwrap();
    let stale = files.iter().find(|file| file["file"] == "src/b.rs").unwrap();
    assert_eq!(stale["stale"], true);
    assert_eq!(stale["hash"], "d3073a400d312ed3d783ad0061b131beca1b2913eb20fa2278266c98bb2f04ef");
    assert!(!result["places"].as_array().unwrap().iter().any(|place| place["file"] == "src/b.rs"));
    assert_eq!(result["completeness"]["complete"], false);
    assert!(result["completeness"]["reasons"].as_array().unwrap().iter().any(|r| r["kind"] == "stale"));
}

#[cfg(unix)]
#[test]
fn zit_xiu_references_stale_symlink_names_link() {
    let repo = repo();
    let outside = ::shared::test_support::TempDir::new("xiu-references-outside");
    let target = outside.join("b.rs");
    let link = repo.root().join("src/b.rs");
    std::fs::rename(&link, &target).unwrap();
    std::os::unix::fs::symlink(&target, &link).unwrap();
    std::fs::write(&target, "use crate::a::helper as h;\n// edited outside\npub fn caller() { h(); }\n").unwrap();

    let result = answer(&repo, answer_references, json!({"symbol":"src/a.rs::helper", "format":"json"}));
    let files = result["files"].as_array().unwrap();
    assert!(files.contains(&json!({"file":"src/b.rs", "hash":null, "stale":true})), "{result}");
    assert!(!files.iter().any(|file| file["file"] == target.to_str().unwrap()), "{result}");
}

macro_rules! rows {
    ($(($test:ident, $id:expr, $files:expr, $expected:expr, $no_place:expr)),+ $(,)?) => {
        $(#[test] fn $test() { check_references($id, $files, &$expected, $no_place); })+
    };
}

rows!(
    (zit_xiu_references_unused_complete, "src/reach.rs::unused", &["src/reach.rs"], [
        json!({"file":"src/reach.rs","line":5,"col":7,"end_col":13,"kind":"definition","verified":true})
    ], ("", 0)),
    (zit_xiu_references_rust, "src/a.rs::helper", &["src/a.rs", "src/b.rs", "src/tests.rs"], [
        json!({"file":"src/a.rs","line":1,"col":7,"end_col":13,"kind":"definition","verified":true}),
        json!({"file":"src/a.rs","line":2,"col":15,"end_col":21,"kind":"use","verified":true}),
        json!({"file":"src/tests.rs","line":6,"col":8,"end_col":14,"kind":"use","verified":false})
    ], ("src/b.rs", 1)),
    (zit_xiu_references_python, "m.py::helper", &["alias.py", "m.py", "test_m.py"], [
        json!({"file":"m.py","line":1,"col":4,"end_col":10,"kind":"definition","verified":true}),
        json!({"file":"m.py","line":2,"col":10,"end_col":16,"kind":"use","verified":true}),
        json!({"file":"alias.py","line":1,"col":14,"end_col":20,"kind":"import","verified":true}),
        json!({"file":"test_m.py","line":2,"col":9,"end_col":15,"kind":"test-name","verified":true}),
        json!({"file":"test_m.py","line":3,"col":4,"end_col":10,"kind":"use","verified":true})
    ], ("alias.py", 3)),
);

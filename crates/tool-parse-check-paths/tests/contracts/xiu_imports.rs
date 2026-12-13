use ::tool_parse_check_paths::xiu_imports::answer_imports;
use serde_json::{json, Value};

use crate::xiu_c_fixture::{assert_hash, json_answer, Repo};

fn check(file: &str, imports: Value) {
    let repo = Repo::new();
    let args = json!({"file": file});
    let result = json_answer(answer_imports(&repo.project, args.as_object().unwrap(), None));
    assert_eq!(result["file"], file);
    assert_hash(&result["hash"]);
    assert_eq!(result["stale"], false);
    assert_eq!(result["imports"], imports);
    assert!(result["indexState"].is_array());
    assert!(result.get("completeness").is_none(), "{result}");
    assert!(result.get("staleFiles").is_none(), "{result}");
    assert_eq!(
        result["files"],
        json!([{"file":file,"hash":result["hash"],"stale":false}]),
        "{result}"
    );
    assert_eq!(
        result
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .take_while(|key| !matches!(*key, "completeness" | "indexState" | "staleFiles"))
            .last(),
        Some("files")
    );
}

macro_rules! rows {
    ($(($name:ident, $file:expr, $imports:expr)),+ $(,)?) => {
        $(#[test] fn $name() { check($file, $imports); })+
    };
}
rows!(
    (
        zit_xiu_imports_rust,
        "imports.rs",
        json!([
            {"line":1,"text":"use a::{b::C, d::{E, F as G}, self};","names":["b::C","d::E","d::F as G","self"],"from":"a"},
            {"line":2,"text":"use regex;","names":["regex"],"from":""}
        ])
    ),
    (
        zit_xiu_imports_python,
        "pkg/mod.py",
        json!([
            {"line":1,"text":"from ..pkg import a, b as c","names":["a","b as c"],"from":"..pkg"},
            {"line":2,"text":"import a.b, c as d","names":["a.b","c as d"],"from":null}
        ])
    ),
);

fn assert_stale(result: &Value, file: &str) {
    assert_eq!(result["completeness"]["complete"], false, "{result}");
    assert!(
        result["completeness"]["reasons"]
            .as_array()
            .unwrap()
            .iter()
            .any(|reason| reason["kind"] == "stale"),
        "{result}"
    );
    assert_eq!(result["staleFiles"], json!([file]), "{result}");
}

#[test]
fn zit_xiu_imports_stale() {
    let repo = Repo::new();
    std::fs::write(repo.dir.path.join("pkg/mod.py"), "import changed\n").unwrap();
    let args = json!({"file":"pkg/mod.py"});
    let result = json_answer(answer_imports(&repo.project, args.as_object().unwrap(), None));
    assert_eq!(result["file"], "pkg/mod.py");
    assert_eq!(
        result["hash"],
        "6cd2496379a7718b033ab28a6587b1f6bacd9528746180da8c4bc8ae3d5aa8e8"
    );
    assert_eq!(result["stale"], true);
    assert_eq!(result["imports"], json!([]));
    assert!(result["indexState"].is_array());
    assert_eq!(
        result["files"],
        json!([{"file":"pkg/mod.py","hash":"6cd2496379a7718b033ab28a6587b1f6bacd9528746180da8c4bc8ae3d5aa8e8","stale":true}]),
        "{result}"
    );
    assert_stale(&result, "pkg/mod.py");
    assert_eq!(
        result
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .take_while(|key| !matches!(*key, "completeness" | "indexState" | "staleFiles"))
            .last(),
        Some("files")
    );
}

#[test]
fn zit_xiu_imports_unindexed_on_disk() {
    let repo = Repo::new();
    std::fs::write(repo.dir.path.join("notes.txt"), "notes\n").unwrap();
    let args = json!({"file":"notes.txt"});
    let result = json_answer(answer_imports(&repo.project, args.as_object().unwrap(), None));
    assert_eq!(result["file"], "notes.txt");
    assert_hash(&result["hash"]);
    assert_eq!(result["stale"], false);
    assert_eq!(result["not_indexed"], ::tool_support::handlers::xiu::NOT_INDEXED);
    assert_eq!(
        result["files"],
        json!([{"file":"notes.txt","hash":result["hash"],"stale":false}]),
        "{result}"
    );
    assert_eq!(
        result
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .take_while(|key| !matches!(*key, "completeness" | "indexState" | "staleFiles"))
            .last(),
        Some("files")
    );
}

#[test]
fn zit_xiu_imports_ignored_on_disk() {
    let repo = Repo::new();
    std::fs::write(repo.dir.path.join(".gitignore"), "ignored/\n").unwrap();
    std::fs::create_dir_all(repo.dir.path.join("ignored")).unwrap();
    std::fs::write(repo.dir.path.join("ignored/x.rs"), "use a::b;\n").unwrap();
    let args = json!({"file":"ignored/x.rs"});
    let result = json_answer(answer_imports(&repo.project, args.as_object().unwrap(), None));
    assert_eq!(result["file"], "ignored/x.rs");
    assert_hash(&result["hash"]);
    assert_eq!(result["stale"], false, "{result}");
    assert_eq!(result["not_indexed"], ::tool_support::handlers::xiu::NOT_INDEXED);
    assert_eq!(result["imports"], json!([]));
    assert_eq!(
        result["files"],
        json!([{"file":"ignored/x.rs","hash":result["hash"],"stale":false}]),
        "{result}"
    );
}

// codechi:test rit

use super::print_files_json;
use ::shared::ExtractionError;
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::Severity;
use ::tool_support::project::test_project::file_record;
use serde_json::{json, Map, Value};

fn print(records: &[FileRecord], members: Value) -> String {
    let files: Vec<&FileRecord> = records.iter().collect();
    let members: Map<String, Value> = members.as_object().unwrap().clone();
    let mut out = Vec::new();
    print_files_json(&files, members, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

fn error(severity: Severity, code: Option<&str>, message: &str, line: Option<u32>) -> ExtractionError {
    ExtractionError {
        message: message.into(),
        file_path: Some("b.py".into()),
        line,
        column: Some(3),
        severity,
        code: code.map(String::from),
    }
}

#[test]
fn each_file_is_its_path_is_test_language_count_size_and_errors_in_order() {
    let mut broken = file_record("b.py", Language::Python, 0);
    broken.size = 42;
    broken.errors = Some(vec![
        error(Severity::Error, Some("parse"), "unexpected token", Some(7)),
        error(Severity::Warning, None, "skipped", None),
    ]);
    let records = [file_record("z.ts", Language::Typescript, 2), broken];
    let members = json!({
        "completeness": {"complete": false, "reasons": [{"kind": "incomplete-index", "detail": "the index's last build or sync did not finish, and a sync is finishing it"}]},
        "indexState": [{"folder": "/repo", "revision": null, "writes": 3}],
        "staleFiles": ["b.py"],
    });
    assert_eq!(
        print(&records, members),
        "{\n  \"files\": [\n    {\n      \"path\": \"z.ts\",\n      \"isTest\": false,\n      \"readsEnv\": null,\n      \"language\": \"typescript\",\n      \"nodeCount\": 2,\n      \"size\": 100,\n      \"errors\": []\n    },\n    \
         {\n      \"path\": \"b.py\",\n      \"isTest\": false,\n      \"readsEnv\": null,\n      \"language\": \"python\",\n      \"nodeCount\": 0,\n      \"size\": 42,\n      \"errors\": [\n        \
         {\n          \"severity\": \"error\",\n          \"code\": \"parse\",\n          \"message\": \"unexpected token\",\n          \"line\": 7\n        },\n        \
         {\n          \"severity\": \"warning\",\n          \"message\": \"skipped\"\n        }\n      ]\n    }\n  ],\n  \
         \"completeness\": {\n    \"complete\": false,\n    \"reasons\": [\n      {\n        \"kind\": \"incomplete-index\",\n        \
         \"detail\": \"the index's last build or sync did not finish, and a sync is finishing it\"\n      }\n    ]\n  },\n  \
         \"indexState\": [\n    {\n      \"folder\": \"/repo\",\n      \"revision\": null,\n      \"writes\": 3\n    }\n  ],\n  \
         \"staleFiles\": [\n    \"b.py\"\n  ]\n}\n"
    );
}

#[test]
fn golden_test_path_is_marked_as_test() {
    let records = [file_record("packages/kits/QueueKit/python/tests/test_conformance.py", Language::Python, 0)];
    assert_eq!(
        print(&records, json!({"indexState": []})),
        "{\n  \"files\": [\n    {\n      \"path\": \"packages/kits/QueueKit/python/tests/test_conformance.py\",\n      \"isTest\": true,\n      \"readsEnv\": null,\n      \"language\": \"python\",\n      \"nodeCount\": 0,\n      \"size\": 100,\n      \"errors\": []\n    }\n  ],\n  \"indexState\": []\n}\n"
    );
}

#[test]
fn reads_env_is_true_false_or_null_beside_is_test() {
    let rows = [
        ("src/config.rs", Language::Rust, "rust", Some(true), "true"),
        ("src/pure.rs", Language::Rust, "rust", Some(false), "false"),
        ("lib/a.rb", Language::Ruby, "ruby", None, "null"),
    ];
    for (path, language, name, reads_env, shown) in rows {
        let mut record = file_record(path, language, 1);
        record.reads_env = reads_env;
        assert_eq!(
            print(&[record], json!({})),
            format!(
                "{{\n  \"files\": [\n    {{\n      \"path\": \"{path}\",\n      \"isTest\": false,\n      \"readsEnv\": {shown},\n      \"language\": \"{name}\",\n      \"nodeCount\": 1,\n      \"size\": 100,\n      \"errors\": []\n    }}\n  ]\n}}\n"
            ),
            "{path}"
        );
    }
}

// codechi:test rit
use ::store::{location::database_path, Store};
use ::tool_parse_check::handlers::xiu_imports::answer_imports;
use ::tool_parse_check::handlers::xiu_module_path::answer_module_path;
use serde_json::{json, Value};

use crate::xiu_c_fixture::Repo;

#[test]
fn incomplete_index_json_answers() {
    let repo = Repo::new();
    let mut failures = Vec::new();
    for (incomplete, state) in [(false, "complete"), (true, "incomplete")] {
        if incomplete {
            Store::open_writer(&database_path(&repo.dir.path)).unwrap().begin_index_job(1000).unwrap();
        }
        for (name, args) in [
            ("module_path", json!({"file":"src/lib.rs", "language":"rust"})),
            ("imports", json!({"file":"imports.rs"})),
        ] {
            let args = args.as_object().unwrap();
            let result = match name {
                "module_path" => answer_module_path(&repo.project, args, None),
                "imports" => answer_imports(&repo.project, args, None),
                _ => unreachable!(),
            };
            let text = &result.content[0].text;
            let parsed = serde_json::from_str::<Value>(text);
            let ok = parsed.as_ref().is_ok_and(|value| {
                let completeness = value.get("completeness");
                let index = value.get("indexState").is_some();
                if incomplete {
                    completeness == Some(&json!({"complete":false,"reasons":[{"kind":"incomplete-index","detail":format!("the index's last build or sync did not finish in {}, and a sync is finishing it", value["indexState"][0]["folder"].as_str().unwrap())}]}))
                        && text.find("\"completeness\"").zip(text.find("\"indexState\"")).is_some_and(|(a, b)| a < b) && index
                } else {
                    completeness.is_none() && index
                }
            });
            if result.is_error || !ok {
                failures.push(format!("{name}/{state}: {text:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

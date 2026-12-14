use serde_json::json;
use tool_blast_handler::handlers::blast::handle_blast;
use tool_support_project::test_project::TestProject;

#[test]
fn invalid_arguments_and_unavailable_diffs_give_guidance_before_reading_the_index() {
    let repo = TestProject::new("blast-guidance", &[], false);
    let project = repo.open();
    for (args, expected) in [
        (json!({"base":1}), "base must be a git ref"),
        (json!({"strict":"false"}), "strict must be true or false"),
        (json!({"format":3}), "format must be"),
        (json!({"format":"yaml","depth":0}), "--format must be"),
        (json!({"depth":true}), "depth must be"),
        (json!({"depth":[]}), "depth must be"),
        (json!({"depth":{}}), "depth must be"),
        (json!({"depth":0,"base":"bad"}), "--depth must be"),
        (json!({"depth":"-1"}), "--depth must be"),
        (json!({"depth":"abc"}), "--depth must be"),
        (json!({"depth":""}), "--depth must be"),
        (json!({"base":"absent"}), "is not in this checkout"),
        (
            json!({"base":null,"strict":null,"format":null,"depth":null}),
            "could not read a diff",
        ),
    ] {
        let answer = handle_blast(&project, args.as_object().unwrap(), None);
        let text = &answer.content[0].text;
        assert!(!answer.is_error && text.contains(expected), "{args}: {text}");
        assert!(!text.contains("Index:"));
    }
}

#[test]
fn json_reports_the_checked_depth_and_session_focus() {
    use shared::{test_repo::git, test_support::TempDir};
    use store::{location::database_path, Store};
    use tool_support::handlers::focus::SESSION_FOCUS_ARG;
    use tool_support_project::IndexedProject;

    let tmp = TempDir::new("blast-json");
    let root = &tmp.path;
    git(root, &["init", "-q"]);
    git(root, &["commit", "--allow-empty", "-q", "-m", "init"]);
    Store::open_writer(&database_path(root)).unwrap().close().unwrap();
    let project = IndexedProject::open(root).unwrap();
    for (depth, expected) in [
        (json!(null), json!(2)),
        (json!("all"), json!(null)),
        (json!("FULL"), json!(null)),
        (json!("max"), json!(null)),
        (json!("2.7"), json!(2)),
        (json!(1.5), json!(1)),
        (json!(" 0xa "), json!(10)),
        (json!(1e12), json!(u32::MAX)),
    ] {
        let args = json!({
            "depth":depth, "strict":true, "base":"HEAD", "format":"json",
            (SESSION_FOCUS_ARG):["src", "lib"]
        });
        let answer = handle_blast(&project, args.as_object().unwrap(), None);
        let text = &answer.content[0].text;
        let value: serde_json::Value = serde_json::from_str(text).unwrap_or_else(|_| panic!("{text}"));
        assert_eq!(value["depth"], expected, "{args}");
        assert_eq!(value["strict"], true);
        assert_eq!(value["outsideFocus"]["dirs"], "src, lib");
        assert!(value["indexState"].is_array());
    }
}

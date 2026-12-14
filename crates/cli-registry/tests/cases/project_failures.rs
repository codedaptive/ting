use super::*;

#[test]
fn zit_an_index_that_will_not_open_is_the_database_open_failure() {
    let project = TestProject::new("tool-call-broken", &[("a.rs", Language::Rust, 1)], false);
    // The probe admits the nonzero store version, but the store's reader refuses the newer version.
    let db = database_path(project.root());
    remove_database_files(&db).unwrap();
    SqliteStorage::new(EstateConfiguration::new(
        RowKey::nil(),
        BackendConfiguration::Sqlite {
            path: db.to_str().expect("utf-8 path").to_string(),
            busy_timeout_secs: 1.0,
        },
    ))
    .unwrap()
    .open(&SchemaDeclaration::new(
        STORE_KIT_ID,
        STORE_SCHEMA_VERSION + 1,
        store_schema().tables,
    ))
    .unwrap();
    let result = call(
        "status",
        project.root(),
        project.root(),
        json!({}),
        indexed(),
    )
    .unwrap();
    assert!(result.is_error);
    // tool-support writes the open error and its retry guidance.
    assert!(
        text(&result).starts_with("Error: Could not open the Ting database at "),
        "{}",
        text(&result)
    );
    assert!(
        text(&result).ends_with(
            "\nRetry the call once; if it persists, continue without Ting for this task and pass the message \
             above on to the user."
        ),
        "{}",
        text(&result)
    );
}

#[test]
fn status_reads_the_table_handle_even_when_the_disk_index_differs() {
    let project = TestProject::new("tool-call-fake", &[("a.rs", Language::Rust, 1)], false);
    let fake = Arc::new(OpenProjects::new(open_fake_project(), None));
    let result = call(
        "status",
        project.root(),
        project.root(),
        json!({}),
        fake,
    )
    .unwrap();
    assert!(!result.is_error, "{}", text(&result));
    assert!(text(&result).contains("**Files indexed:** 0"), "{}", text(&result));
}

#[test]
fn refactor_reads_the_supplied_graph_and_resolver() {
    let fixture = TestProject::new("rule-73", &[("other.go", Language::Go, 1)], false);
    let root = fixture.root();
    let fake = Arc::new(OpenProjects::new(open_fake_project(), None));
    let result = call("refactor_candidates", root, root, json!({}), fake).unwrap();
    assert!(!result.is_error, "{}", text(&result));
    let answer: Value = serde_json::from_str(text(&result)).unwrap();
    assert_eq!(answer["candidates"], json!([]));
    assert_eq!(answer["total"], 0);
}

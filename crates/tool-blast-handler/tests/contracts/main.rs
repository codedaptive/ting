mod focus;
mod guidance;
mod reports;
mod sessions;

#[test]
fn jin_lists_distinct_results_in_text_and_each_file_registration_in_json() {
    use serde_json::json;
    use tool_blast_handler::jin::{jin_json, jin_lines, JinTest};

    assert!(jin_lines(&[]).is_empty());
    let rows: Vec<_> = [("a", "one", "pass"), ("a", "two", "pass"), ("b", "two", "fail")]
        .into_iter()
        .map(|(test, file, outcome)| JinTest {
            test: test.into(),
            file: file.into(),
            outcome: outcome.into(),
        })
        .collect();
    let lines = jin_lines(&rows).join("\n");
    assert!(lines.contains("2 tests") && lines.contains("1 last passed there, 1 did not"));
    assert_eq!(lines.matches("`a`").count(), 1);
    let mut report = json!({"basis":"HEAD"});
    jin_json(&mut report, &rows);
    assert_eq!(report["basis"], "HEAD");
    assert_eq!(report["jin"]["tests"].as_array().unwrap().len(), 3);
    assert_eq!(
        report["jin"]["tests"][1],
        json!({"test":"a","file":"two","outcome":"pass"})
    );
}

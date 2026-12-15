use ::extract_base::markup::now_ms;
use ::extract_base::rust::RustExtractor;
use ::extract_base::tree_sitter::extract_tree_sitter_timed;
use extract_base_context::ExtractCancel;
use extract_base::KernelError;
use ::shared_model::EdgeKind;
use std::process::Command;

const SOURCE: &str = "fn first() { second(); } fn second() { third(); } fn third() {}";

#[test]
fn zit_every_node_has_the_same_timestamp_within_the_call() {
    let before = now_ms();
    let result = extract_tree_sitter_timed("src/test.rs", SOURCE, &RustExtractor, &ExtractCancel::new())
        .expect("the walk succeeds");
    let after = now_ms();

    assert!(result.nodes.len() > 1);
    for node in &result.nodes {
        assert!((before..=after).contains(&node.updated_at), "{}: {} not in {before}..={after}", node.name, node.updated_at);
        assert_eq!(node.updated_at, result.nodes[0].updated_at, "{}", node.name);
    }
}

#[test]
fn zit_duration_is_set_by_the_wrapper() {
    let result = extract_tree_sitter_timed("src/test.rs", SOURCE, &RustExtractor, &ExtractCancel::new())
        .expect("the walk succeeds");
    assert!(result.duration_ms.is_finite());
    assert!(result.duration_ms > 0.0);
}

#[test]
fn zit_value_refs_environment_controls_file_constant_reads() {
    if let Ok(case) = std::env::var("TESSERA_TEST_VALUE_REFS_CASE") {
        let result = extract_tree_sitter_timed(
            "src/test.rs",
            "const OTHER_LIMIT: u32 = 1;\nfn reader() { consume(OTHER_LIMIT); }\n",
            &RustExtractor,
            &ExtractCancel::new(),
        ).expect("the walk succeeds");
        let reader = result.nodes.iter().find(|node| node.name == "reader").expect("reader node");
        let constant = result.nodes.iter().find(|node| node.name == "OTHER_LIMIT").expect("constant node");
        let edges: Vec<_> = result.edges.iter().filter(|edge| {
            edge.kind == EdgeKind::References && edge.source == reader.id && edge.target == constant.id
        }).collect();
        match case.as_str() {
            "disabled" => assert_eq!(edges.len(), 0),
            "unset" | "enabled" => {
                assert_eq!(edges.len(), 1);
                assert_eq!(edges[0].metadata.as_ref().and_then(|m| m.get("valueRef")), Some(&serde_json::Value::Bool(true)));
            }
            _ => panic!("unexpected child case: {case}"),
        }
        return;
    }

    for case in ["disabled", "unset", "enabled"] {
        let mut command = Command::new(std::env::current_exe().expect("test executable"));
        command.args(["--exact", "tree_sitter_timed::zit_value_refs_environment_controls_file_constant_reads", "--nocapture"])
            .env("TESSERA_TEST_VALUE_REFS_CASE", case);
        if case == "disabled" {
            command.env("CCTING_VALUE_REFS", "0");
        } else if case == "enabled" {
            command.env("CCTING_VALUE_REFS", "1");
        } else {
            command.env_remove("CCTING_VALUE_REFS");
        }
        let output = command.output().expect("run environment child");
        assert!(output.status.success(), "{case}:\n{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed; 0 failed;"), "child test did not run: {output:?}");
    }
}

#[test]
fn zit_set_token_returns_cancelled() {
    let cancel = ExtractCancel::new();
    cancel.set();
    let result = extract_tree_sitter_timed("src/test.rs", SOURCE, &RustExtractor, &cancel);
    assert!(matches!(result, Err(KernelError::Cancelled)));
}

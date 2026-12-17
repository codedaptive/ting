use super::*;

#[test]
pub(super) fn zit_index_state_read_retries_after_a_write() {
    let repo = indexed("read-retry");
    let project = repo.project();
    let writer = writer(repo.root());
    let initial = writer.write_count().unwrap();
    let calls = Cell::new(0);
    let StateRead::Read { value, states } = (&project as &dyn tool_protocol::ProjectHandle).read_state(|p| {
        calls.set(calls.get() + 1);
        let seen = p.graph().node_by_id("new-node")?.map(|node| node.id);
        if calls.get() == 1 {
            let nodes = [crate::project::node("new-node", ::shared_model::NodeKind::Function, "new_node", "new.rs", 1)];
            let files = [crate::project::file("new.rs")];
            writer.begin_index_job(AT)?;
            writer.finish_index_job(&StoreBatch { nodes: &nodes, files: &files, ..StoreBatch::default() }, &[], AT)?;
        }
        Ok(seen)
    }).unwrap() else { panic!("one write must settle"); };
    assert_eq!(calls.get(), 2);
    assert_eq!(value.as_deref(), Some("new-node"));
    assert_eq!(states.len(), 1);
    assert_eq!(states[0].writes, initial + 1);
    assert_eq!(states[0].recorded_revision.as_deref(), Some(REVISION));
    assert_eq!(states[0].completion, IndexCompletion::Complete);
    let StateRead::Read { value, states } = (&project as &dyn tool_protocol::ProjectHandle).read_state(|p| p.graph().node_by_id("new-node")).unwrap() else { panic!("next read must settle"); };
    assert_eq!(value.map(|node| node.id).as_deref(), Some("new-node"));
    assert_eq!(states.len(), 1);
    assert_eq!(states[0].writes, initial + 1);
}

pub(super) fn zit_index_state_unsettled_has_no_rows() {
    let repo = indexed("unsettled");
    let project = repo.project();
    let writer = writer(repo.root());
    let initial = writer.write_count().unwrap();
    let calls = Cell::new(0);
    let result = answer_in_one_state(&project, |_| {
        calls.set(calls.get() + 1);
        finish(&writer, REVISION);
        OneStateAnswer::Answer { body: "a row that must not appear".into(), tail: String::new(), completeness: None, used: vec![] }
    });
    assert!(!result.is_error);
    assert_eq!(calls.get(), 3);
    assert_eq!(result.content[0].text, format!("May be missing edges: cut short by the index changing during all 3 reads\nIndex: {REVISION} write {}", initial + 3));
}

pub(super) fn zit_index_state_unsettled_incomplete_names_both() {
    let repo = indexed("unsettled-incomplete");
    let project = repo.project();
    let writer = writer(repo.root());
    let initial = writer.write_count().unwrap();
    writer.begin_index_job(AT).unwrap();
    let calls = Cell::new(0);
    let result = answer_in_one_state(&project, |_| {
        calls.set(calls.get() + 1);
        finish(&writer, REVISION);
        writer.begin_index_job(AT).unwrap();
        OneStateAnswer::Answer { body: "a row that must not appear".into(), tail: String::new(), completeness: None, used: vec![] }
    });
    assert!(!result.is_error);
    assert_eq!(calls.get(), 3);
    assert_eq!(result.content[0].text, format!("May be missing edges: cut short by the index changing during all 3 reads; the index's last build or sync did not finish\nIndex: {REVISION} write {}", initial + 3));
}

pub(super) fn zit_index_state_incomplete_build() {
    let repo = indexed("incomplete");
    let writer = writer(repo.root());
    let writes = writer.write_count().unwrap();
    writer.begin_index_job(AT).unwrap();
    let project = repo.project();
    let args = json!({"symbol":"target"});
    let result = handle_callers(&project, args.as_object().unwrap(), None);
    assert!(!result.is_error);
    assert!(result.content[0].text.ends_with(&format!("May be missing edges: the index's last build or sync did not finish\nIndex: {REVISION} write {writes}")), "{}", result.content[0].text);
}

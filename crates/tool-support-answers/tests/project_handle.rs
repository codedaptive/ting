use project_fake::FakeProject;

#[test]
fn plain_index_has_no_catch_up_guidance() {
    let project = FakeProject::new("/fixture");
    for judged in [false, true] {
        assert!(tool_support_answers::stale_layer_read(&project, judged).is_none());
    }
}

#[test]
fn pending_read_failure_keeps_the_index_diagnostic() {
    use tool_protocol::ProjectHandle;
    use tool_support_answers::{answer_json_in_one_state_caught_up, answer_json_in_one_state_with_folder, OneStateAnswer};

    let project = FakeProject::new("/fixture");
    for with_folder in [false, true] {
        project.record_error(graph_data::GraphError::ReadOnly);
        let read = |_: &dyn ProjectHandle| OneStateAnswer::Answer {
            body: "{}".into(), tail: String::new(), completeness: None, used: Vec::new(),
        };
        let answer = if with_folder {
            answer_json_in_one_state_with_folder(&project, read)
        } else {
            answer_json_in_one_state_caught_up(&project, None, read)
        };
        assert!(answer.is_error);
        assert!(answer.content[0].text.contains("the index was opened for reading; writes need the builder"));
        assert!(project.take_error().is_none());
    }
}

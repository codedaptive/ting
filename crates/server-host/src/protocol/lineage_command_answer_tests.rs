// codechi:test zut
use super::lineage_command_answer::lineage_command_answer;
use ::server_core::protocol::lineage_guidance;
use serde_json::json;
use std::path::Path;

#[test]
fn zut_lineage_command_answer_prints_the_guidance_and_exits_by_command() {
    let guidance = lineage_guidance(Path::new("/work/topic"), 9);
    let text = format!("{guidance}\n");
    let object = format!("{}\n", json!({"message": guidance}));
    for (json, exits_zero, stdout, exit_code) in [
        (false, false, &text, 1),
        (false, true, &text, 0),
        (true, false, &object, 1),
        (true, true, &object, 0),
    ] {
        assert_eq!(
            lineage_command_answer(Path::new("/work/topic"), 9, json, exits_zero).unwrap(),
            json!({"stdout": stdout, "stderr": "", "exitCode": exit_code}),
            "json={json} exits_zero={exits_zero}"
        );
    }
}

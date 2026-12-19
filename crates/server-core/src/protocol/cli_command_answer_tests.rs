// codechi:test zut
use super::CliCommandAnswer;
use serde_json::json;

#[test]
fn zut_cli_command_answer_wire_shape() {
    let answer = CliCommandAnswer {
        stdout: "a\n".into(),
        stderr: "b\n".into(),
        exit_code: 1,
        kind: super::AnswerKind::Answer,
    };
    let stale = CliCommandAnswer { kind: super::AnswerKind::StaleLayerGuidance, ..answer.clone() };
    assert_eq!(serde_json::to_value(stale).unwrap(), serde_json::to_value(&answer).unwrap());
    let wire = json!({"stdout": "a\n", "stderr": "b\n", "exitCode": 1});
    assert_eq!(serde_json::to_value(&answer).unwrap(), wire);
    assert_eq!(serde_json::from_value::<CliCommandAnswer>(wire).unwrap(), answer);
    assert!(serde_json::from_value::<CliCommandAnswer>(json!({"stdout": "a"})).is_err());
}

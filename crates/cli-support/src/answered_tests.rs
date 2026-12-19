use crate::Answered;
use ::server_core::protocol::{AnswerKind, CliCommandAnswer};

#[test]
fn into_cli_answer_preserves_status_kind_and_streams() {
    for (answered, exit_code, kind) in [
        (Answered::from(0), 0, AnswerKind::Answer),
        (Answered::from(1), 1, AnswerKind::Answer),
        (Answered { exit_code: 0, kind: AnswerKind::StaleLayerGuidance }, 0, AnswerKind::StaleLayerGuidance),
    ] {
        assert_eq!(
            answered.into_cli_answer(b"out\xff", b"err"),
            CliCommandAnswer { stdout: "out\u{fffd}".into(), stderr: "err".into(), exit_code, kind },
            "{answered:?}"
        );
    }
}

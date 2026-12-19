use ::server_core::protocol::{AnswerKind, CliCommandAnswer};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Answered {
    pub exit_code: i32,
    pub kind: AnswerKind,
}

impl From<i32> for Answered {
    fn from(exit_code: i32) -> Self {
        Self { exit_code, kind: AnswerKind::Answer }
    }
}

impl Answered {
    pub fn into_cli_answer(self, out: &[u8], err: &[u8]) -> CliCommandAnswer {
        CliCommandAnswer {
            stdout: String::from_utf8_lossy(out).into_owned(),
            stderr: String::from_utf8_lossy(err).into_owned(),
            exit_code: self.exit_code,
            kind: self.kind,
        }
    }
}

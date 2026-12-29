use std::path::PathBuf;

pub(super) enum AnswerSource {
    Path(PathBuf),
    Bytes(Vec<u8>),
}

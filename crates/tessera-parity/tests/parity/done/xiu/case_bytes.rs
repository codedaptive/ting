//! The bytes of a file done-11.sh copied right after a case's call.
use super::XiuAnswers;

/// `bytes/<case>/<path>`, or an error naming it when the folder holds no such copy.
pub fn case_bytes<'a>(answers: &'a XiuAnswers, case: &str, path: &str) -> Result<&'a [u8], String> {
    answers
        .bytes
        .get(&(case.to_string(), path.to_string()))
        .map(Vec::as_slice)
        .ok_or_else(|| format!("no bytes/{case}/{path}"))
}

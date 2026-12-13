//! UTF-16 character cost of response lines, including each join delimiter.
use ::search::search::js_length;
pub fn room_for_lines(block: &[String]) -> i64 {
    block.iter().map(|s| js_length(s) as i64 + 1).sum()
}

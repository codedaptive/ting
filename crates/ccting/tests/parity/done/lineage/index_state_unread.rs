use super::answer_value;

pub fn index_state_unread(raw: &str, part: &str) -> bool {
    answer_value(raw)["notReadInTime"]
        .as_array()
        .is_some_and(|parts| parts.iter().any(|listed| listed == part))
}

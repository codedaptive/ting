pub(crate) fn split_trailer(answer: &str) -> (&str, &str) {
    let end = answer.find("\n--- stderr ---\n").or_else(|| answer.rfind("\n--- exit "));
    answer.split_at(end.unwrap_or(answer.len()))
}

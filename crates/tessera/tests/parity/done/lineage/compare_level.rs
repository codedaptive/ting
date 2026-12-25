pub fn compare_level(answer: &str) -> Option<usize> {
    answer.split('/').nth(1)?.strip_prefix("level-")?.parse().ok().filter(|n| *n > 0)
}

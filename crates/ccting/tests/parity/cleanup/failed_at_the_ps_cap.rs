pub(super) fn failed_at_the_ps_cap(stderr: &str) -> bool {
    let capped = stderr.lines().any(|line| {
        line.strip_prefix("fork: stop unproven: ").is_some_and(|fields| {
            let fields: Vec<&str> = fields.split_whitespace().collect();
            ["kind=timeout", "cap_ms=2000", "attempt=2/2"]
                .iter()
                .all(|field| fields.contains(field))
        })
    });
    capped && !stderr.contains("kind=deadline") && !stderr.contains("kind=generic")
}

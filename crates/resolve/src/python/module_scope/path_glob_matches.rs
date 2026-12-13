pub(super) fn path_glob_matches(pattern: &str, path: &str) -> bool {
    matches_sequence(pattern.split('/'), path.split('/'), "**", |part, name| {
        if part.contains('*') {
            matches_sequence(part.chars(), name.chars(), '*', |a, b| a == b)
        } else {
            part == name
        }
    })
}

fn matches_sequence<T: Copy + Eq>(
    pattern: impl Iterator<Item = T>,
    input: impl Iterator<Item = T>,
    wildcard: T,
    matches: impl Fn(T, T) -> bool,
) -> bool {
    let input: Vec<_> = input.collect();
    let mut matched = vec![false; input.len() + 1];
    matched[0] = true;
    for token in pattern {
        if token == wildcard {
            for i in 1..=input.len() {
                matched[i] = matched[i] || matched[i - 1];
            }
        } else {
            for i in (0..input.len()).rev() {
                matched[i + 1] = matched[i] && matches(token, input[i]);
            }
            matched[0] = false;
        }
    }
    matched[input.len()]
}

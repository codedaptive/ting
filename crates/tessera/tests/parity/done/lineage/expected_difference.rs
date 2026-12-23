pub fn expected_difference(table: &str, check: &str, version: &str) -> Option<String> {
    let version = version.split_whitespace().next()?;
    table.lines().filter(|line| !line.starts_with('#')).find_map(|line| {
        let (key, rest) = line.split_once('\t')?;
        let (build, reason) = rest.split_once('\t')?;
        (key == check && build == version).then(|| reason.to_owned())
    })
}

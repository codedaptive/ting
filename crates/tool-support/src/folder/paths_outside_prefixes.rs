pub(crate) fn paths_outside_prefixes<'a>(
    paths: impl IntoIterator<Item = &'a str>,
    prefixes: &[String],
) -> Vec<&'a str> {
    paths.into_iter().filter(|path| !super::prefixes_hold(prefixes, path)).collect()
}

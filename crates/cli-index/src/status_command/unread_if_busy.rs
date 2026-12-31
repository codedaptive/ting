pub(super) fn unread_if_busy<T, E: std::fmt::Display>(
    read: Result<T, E>,
    busy: impl Fn(&E) -> bool,
) -> Result<Option<T>, String> {
    match read {
        Ok(value) => Ok(Some(value)),
        Err(error) if busy(&error) => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

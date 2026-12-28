use ::server_core::deadline::Deadline;

pub(super) fn retry_while_busy<T, E>(
    deadline: &Deadline,
    pause: impl Fn(),
    mut read: impl FnMut() -> Result<T, E>,
    busy: impl Fn(&E) -> bool,
) -> Option<Result<T, E>> {
    loop {
        match read() {
            Err(error) if busy(&error) => {
                if deadline.remaining()?.is_zero() {
                    return None;
                }
                pause();
            }
            result => return Some(result),
        }
    }
}

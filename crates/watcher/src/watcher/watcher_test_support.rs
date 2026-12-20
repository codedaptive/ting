pub(super) fn os_error(code: i32) -> notify::Error {
    notify::Error::io(std::io::Error::from_raw_os_error(code))
}

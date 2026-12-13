//! Manual-mock path recognition (fork 4fdda779, name-matcher.ts:2244-2246).

/// A path below a `__mocks__/` directory, case-insensitive and with either separator (4fdda779).
pub fn is_manual_mock_path(file_path: &str) -> bool {
    file_path
        .replace('\\', "/")
        .to_lowercase()
        .split('/')
        .rev()
        .skip(1)
        .any(|part| part == "__mocks__")
}

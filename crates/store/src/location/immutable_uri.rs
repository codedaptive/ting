use std::path::Path;

pub(super) fn immutable_uri(path: &Path) -> Option<String> {
    let text = path.to_str()?;
    #[cfg(windows)]
    let text = &text.replace('\\', "/");
    let mut encoded = String::new();
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' | b':' => {
                encoded.push(char::from(byte));
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    let prefix = match (path.is_absolute(), encoded.starts_with('/')) {
        (true, true) => "file://",
        (true, false) => "file:///",
        (false, _) => "file:",
    };
    Some(format!("{prefix}{encoded}?mode=ro&immutable=1"))
}

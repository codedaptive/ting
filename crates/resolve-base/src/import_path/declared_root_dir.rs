use crate::paths::join_path;

pub(crate) fn declared_root_dir(service: &str, raw: &str) -> Option<String> {
    let dir = raw.trim();
    let dir = dir.strip_prefix(['"', '\'']).unwrap_or(dir);
    let dir = dir.strip_suffix(['"', '\'']).unwrap_or(dir);
    let dir = dir.strip_prefix("./").unwrap_or(dir).trim_end_matches('/');
    if dir.is_empty()
        || dir == "."
        || dir.starts_with("..")
        || dir.starts_with(['/', '\\'])
        || matches!(dir.as_bytes(), [b'a'..=b'z' | b'A'..=b'Z', b':', ..])
    {
        return None;
    }
    Some(join_path(service, dir))
}

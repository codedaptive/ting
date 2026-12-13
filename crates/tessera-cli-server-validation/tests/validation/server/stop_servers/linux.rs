use super::*;

#[cfg(target_os = "linux")]
pub(super) fn process_ids() -> io::Result<Vec<i32>> {
    std::fs::read_dir("/proc")?
        .map(|entry| Ok(entry?.file_name().to_str().and_then(|name| name.parse().ok())))
        .filter_map(|result| result.transpose())
        .collect()
}

#[cfg(target_os = "linux")]
pub(super) fn process_environment(pid: i32) -> io::Result<Vec<Vec<u8>>> {
    Ok(std::fs::read(format!("/proc/{pid}/environ"))?
        .split(|byte| *byte == 0)
        .map(<[u8]>::to_vec)
        .collect())
}

#[cfg(target_os = "linux")]
pub(super) fn read_process_info(pid: i32) -> io::Result<Option<ProcessInfo>> {
    use std::os::unix::fs::MetadataExt;
    let uid = std::fs::metadata(format!("/proc/{pid}"))?.uid();
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat"))?;
    // comm can contain spaces and parentheses; fields after its final closing parenthesis begin at 3.
    let (_, fields) = stat
        .rsplit_once(") ")
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "truncated /proc stat"))?;
    let mut fields = fields.split_whitespace();
    match fields.next() {
        Some("Z" | "X") => return Ok(None),
        Some(_) => (),
        None => return Err(io::Error::new(io::ErrorKind::InvalidData, "missing process status")),
    }
    let start = fields
        .nth(18)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing process start time"))?
        .parse::<u64>()
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let command = std::fs::read(format!("/proc/{pid}/comm"))?;
    Ok(Some(ProcessInfo {
        uid,
        start,
        command: command.strip_suffix(b"\n").unwrap_or(&command).to_vec(),
    }))
}

#[cfg(target_os = "linux")]
pub(super) fn started_since(_start: u64, _since: SystemTime) -> bool {
    // Linux may omit the creation-time filter; start ticks still identify pid reuse.
    true
}

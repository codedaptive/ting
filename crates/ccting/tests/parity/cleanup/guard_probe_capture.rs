//! Typed non-signalling group observation. Uses unsafe solely for libc kill(-pgid, 0), after checked validation.
use super::{guard_probe_classify, GuardProbeFact};

pub fn guard_probe_capture(pgid: u32, injected: Option<Option<i32>>) -> GuardProbeFact {
    let mut fact = GuardProbeFact {
        pgid,
        source: "libc::kill(-pgid, 0)",
        returned: None,
        errno: None,
        absent: Err("group probe has no outcome".to_string()),
    };
    // -1 has special kill semantics; zero and nonrepresentable group IDs cannot identify an owned group either.
    let Some(group) = i32::try_from(pgid)
        .ok()
        .filter(|pid| *pid > 1)
        .and_then(i32::checked_neg)
    else {
        fact.absent = Err(format!("invalid process group {pgid}"));
        return fact;
    };
    if let Some(errno) = injected {
        fact.source = "fixture injection";
        fact.errno = errno;
        fact.absent = guard_probe_classify(errno);
        return fact;
    }
    // SAFETY: a validated negative group ID and signal zero only inspect existence; no process is signalled.
    let returned = unsafe { libc::kill(group, 0) };
    // Capture errno immediately: formatting or any later OS call must not replace the syscall's evidence.
    let errno = if returned == -1 {
        std::io::Error::last_os_error().raw_os_error()
    } else {
        None
    };
    fact.returned = Some(returned);
    fact.errno = errno;
    fact.absent = match returned {
        0 => Ok(false),
        -1 => guard_probe_classify(errno),
        other => Err(format!(
            "group {pgid} probe returned unknown result {other}"
        )),
    };
    fact
}

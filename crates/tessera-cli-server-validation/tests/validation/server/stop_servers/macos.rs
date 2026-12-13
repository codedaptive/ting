use super::*;

#[cfg(target_os = "macos")]
pub(super) fn process_ids() -> io::Result<Vec<i32>> {
    // SAFETY: a null buffer requests the number of process slots without writing memory.
    let count = unsafe { libc::proc_listallpids(std::ptr::null_mut(), 0) };
    if count <= 0 {
        return Err(io::Error::last_os_error());
    }
    // Spare slots cover processes born between sizing and listing; retry if the buffer fills.
    let mut capacity = usize::try_from(count).unwrap() * 2;
    loop {
        let mut pids = vec![0_i32; capacity];
        let bytes = i32::try_from(std::mem::size_of_val(pids.as_slice())).unwrap();
        // SAFETY: the initialized allocation holds exactly `bytes` bytes of writable pid slots.
        let count = unsafe { libc::proc_listallpids(pids.as_mut_ptr().cast(), bytes) };
        if count <= 0 {
            return Err(io::Error::last_os_error());
        }
        let count = usize::try_from(count).unwrap();
        if count < capacity {
            pids.truncate(count);
            pids.retain(|pid| *pid > 0);
            return Ok(pids);
        }
        capacity *= 2;
    }
}

#[cfg(target_os = "macos")]
fn sysctl_bytes(mib: &mut [i32]) -> io::Result<Vec<u8>> {
    let mut length = 0;
    // SAFETY: mib is readable, length is writable, and a null output requests the required size.
    let result = unsafe {
        libc::sysctl(
            mib.as_mut_ptr(),
            u32::try_from(mib.len()).unwrap(),
            std::ptr::null_mut(),
            &mut length,
            std::ptr::null_mut(),
            0,
        )
    };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    let mut bytes = vec![0; length];
    // SAFETY: the kernel receives the allocated output length and cannot write beyond this buffer.
    let result = unsafe {
        libc::sysctl(
            mib.as_mut_ptr(),
            u32::try_from(mib.len()).unwrap(),
            bytes.as_mut_ptr().cast(),
            &mut length,
            std::ptr::null_mut(),
            0,
        )
    };
    if result != 0 {
        return Err(io::Error::last_os_error());
    }
    bytes.truncate(length);
    Ok(bytes)
}

#[cfg(target_os = "macos")]
pub(super) fn process_environment(pid: i32) -> io::Result<Vec<Vec<u8>>> {
    let bytes = sysctl_bytes(&mut [libc::CTL_KERN, libc::KERN_PROCARGS2, pid])?;
    environment_bytes_from_procargs2(&bytes)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "truncated KERN_PROCARGS2"))
}

#[cfg(target_os = "macos")]
pub(super) fn read_process_info(pid: i32) -> io::Result<Option<ProcessInfo>> {
    let bytes = sysctl_bytes(&mut [libc::CTL_KERN, libc::KERN_PROC, libc::KERN_PROC_PID, pid])?;
    if bytes.is_empty() {
        return Ok(None);
    }
    // libc omits kinfo_proc. In the 64-bit sys/sysctl.h ABI, kp_proc.p_starttime is at zero,
    // kp_proc.p_stat at 36, p_comm at 243, and kp_eproc.e_ucred.cr_uid at 420 (extern_proc + 124).
    // Decode only those fields, without casting an unaligned buffer to an absent libc structure.
    if bytes.len() < 424 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "truncated kinfo_proc",
        ));
    }
    if bytes[36] == 5 {
        // SZOMB: the process has exited, so arguments are no longer readable or needed.
        return Ok(None);
    }
    let seconds = u64::try_from(i64::from_ne_bytes(bytes[..8].try_into().unwrap()))
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let micros = u64::try_from(i32::from_ne_bytes(bytes[8..12].try_into().unwrap()))
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    Ok(Some(ProcessInfo {
        uid: u32::from_ne_bytes(bytes[420..424].try_into().unwrap()),
        start: seconds * 1_000_000 + micros,
        command: bytes[243..259]
            .iter()
            .copied()
            .take_while(|byte| *byte != 0)
            .collect(),
    }))
}

#[cfg(target_os = "macos")]
pub(super) fn started_since(start: u64, since: SystemTime) -> bool {
    SystemTime::UNIX_EPOCH + Duration::from_micros(start) >= since
}

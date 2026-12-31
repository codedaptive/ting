pub fn lock_temp_suffix(pid: u32, nanos: u128, n: u64) -> String {
    format!(".{pid}.{nanos}.{n}.tmp")
}

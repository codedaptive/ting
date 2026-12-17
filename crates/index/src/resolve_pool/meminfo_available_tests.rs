// codechi:test zut
use super::meminfo_available::meminfo_available;

#[test]
fn zut_reads_available_kibibytes_not_free_memory() {
    let meminfo = "MemTotal:       8000000 kB\nMemFree:          10000 kB\n\
MemAvailable:   1234567 kB\nBuffers: 100 kB\n";
    assert_eq!(meminfo_available(meminfo), Some(1_264_196_608));
}

#[test]
fn zut_missing_available_line_is_none() {
    assert_eq!(meminfo_available("MemFree: 1000 kB\nCached: 900 kB\n"), None);
    assert_eq!(meminfo_available("NotMemAvailable: 123 kB\n"), None);
}

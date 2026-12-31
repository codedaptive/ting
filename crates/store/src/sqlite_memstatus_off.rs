use std::os::raw::c_int;
use std::sync::OnceLock;

const SQLITE_OK: c_int = 0;
const SQLITE_CONFIG_MEMSTATUS: c_int = 9;

extern "C" {
    fn sqlite3_config(op: c_int, ...) -> c_int;
}

static ACCEPTED: OnceLock<bool> = OnceLock::new();

pub fn sqlite_memstatus_off() -> bool {
    *ACCEPTED.get_or_init(|| {
        unsafe { sqlite3_config(SQLITE_CONFIG_MEMSTATUS, 0 as c_int) == SQLITE_OK }
    })
}

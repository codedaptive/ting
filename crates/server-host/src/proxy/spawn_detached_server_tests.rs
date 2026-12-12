use super::spawn_detached_server;
use crate::daemon::ServerPaths;
use ::shared::test_repo::TempDir;

#[cfg(windows)]
static STD_HANDLES: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(windows)]
#[test]
fn spawning_leaves_the_callers_std_handles_uninheritable() {
    use windows_sys::Win32::Foundation::{
        GetHandleInformation, SetHandleInformation, HANDLE_FLAG_INHERIT, INVALID_HANDLE_VALUE,
    };
    use windows_sys::Win32::System::Console::{GetStdHandle, STD_OUTPUT_HANDLE};

    let tmp = TempDir::new("spawn-handles");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    let _guard = STD_HANDLES.lock().unwrap();
    // SAFETY: The process owns stdout; the test borrows it without closing it.
    let stdout = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) };
    assert!(!stdout.is_null() && stdout != INVALID_HANDLE_VALUE);
    let inherited = || {
        let mut flags = 0;
        // SAFETY: stdout was checked above and flags is writable for the call.
        let read = unsafe { GetHandleInformation(stdout, &mut flags) };
        assert_ne!(read, 0);
        flags & HANDLE_FLAG_INHERIT != 0
    };
    // SAFETY: Only the inheritance bit of the checked stdout handle is changed.
    let set = unsafe { SetHandleInformation(stdout, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT) };
    assert_ne!(set, 0);
    assert!(inherited());
    spawn_detached_server(&paths).unwrap();
    assert!(!inherited());
}

#[test]
fn starts_the_binary_with_its_output_going_to_the_state_dirs_log() {
    #[cfg(windows)]
    let _guard = STD_HANDLES.lock().unwrap();
    let tmp = TempDir::new("spawn");
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    spawn_detached_server(&paths).unwrap();
    assert!(paths.log_file.exists());
}

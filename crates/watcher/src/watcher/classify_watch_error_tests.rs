// codechi:test zit
use super::classify_watch_error::classify_watch_error;
use super::watch_error_kind::WatchErrorKind;
use super::watcher_test_support::os_error;

#[test]
fn descriptor_exhaustion_by_code_or_by_message() {
    #[cfg(unix)]
    {
        assert_eq!(classify_watch_error(&os_error(24)), WatchErrorKind::Exhausted);
        assert_eq!(classify_watch_error(&os_error(23)), WatchErrorKind::Exhausted);
    }
    assert_eq!(classify_watch_error(&notify::Error::generic("EMFILE: too many open files")), WatchErrorKind::Exhausted);
    let bare = notify::Error::io(std::io::Error::other("Too many open files"));
    assert_eq!(classify_watch_error(&bare), WatchErrorKind::Exhausted);
}

#[test]
fn the_inotify_budget_is_a_limit_not_exhaustion() {
    assert_eq!(classify_watch_error(&notify::Error::new(notify::ErrorKind::MaxFilesWatch)), WatchErrorKind::InotifyLimit);
    let enospc = classify_watch_error(&os_error(28));
    assert_eq!(enospc, if cfg!(target_os = "linux") { WatchErrorKind::InotifyLimit } else { WatchErrorKind::Other });
}

#[test]
fn anything_else_is_other() {
    assert_eq!(classify_watch_error(&notify::Error::path_not_found()), WatchErrorKind::Other);
    assert_eq!(classify_watch_error(&os_error(13)), WatchErrorKind::Other);
    assert_eq!(classify_watch_error(&notify::Error::generic("permission denied")), WatchErrorKind::Other);
}

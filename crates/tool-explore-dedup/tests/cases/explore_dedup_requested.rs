use std::ffi::{OsStr, OsString};

use tool_explore_dedup::*;

/// The thread's setting decides, whatever the runner's environment holds: an unset setting is off even when the
/// environment opts in. The environment fallback is the production path the unset session tests run.
#[test]
fn the_thread_setting_decides_the_opt_in() {
    let mut rows: Vec<(Option<OsString>, bool)> = vec![
        (Some("1".into()), true),
        (Some(" TRUE ".into()), true),
        (Some("on".into()), true),
        (Some("0".into()), false),
        (Some("".into()), false),
        (Some("\u{feff}YeS\u{a0}".into()), true),
        (Some("\u{85}true".into()), false),
        (None, false),
    ];
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        rows.push((Some(OsStr::from_bytes(b"1\xff").to_os_string()), false));
    }
    for (value, expected) in rows {
        assert_eq!(with_explore_dedup(value.as_deref(), explore_dedup_requested), expected, "{value:?}");
    }
}

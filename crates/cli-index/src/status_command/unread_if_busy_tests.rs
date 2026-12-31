// codechi:test zut
use super::unread_if_busy::unread_if_busy;

#[test]
fn unread_if_busy_maps_results() {
    for (read, expected) in [
        (Ok(7), Ok(Some(7))),
        (Err("busy".to_string()), Ok(None)),
        (Err("broken".to_string()), Err("broken".to_string())),
    ] {
        assert_eq!(unread_if_busy(read, |error| error == "busy"), expected);
    }
}

use super::WatchProbe;

pub fn watch_turned_off(probe: &WatchProbe) -> bool {
    probe.var("CCTING_NO_WATCH").as_deref() == Some("1")
}

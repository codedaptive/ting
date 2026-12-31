use super::TING;

pub fn install_changed_line(reason: &str) -> String {
    ccsrv_daemon::install_changed_line(&TING, reason)
}

use super::exit_idle::EXIT_IDLE;

pub(super) fn ordinary_exit(code: Option<i32>) -> bool {
    code == Some(EXIT_IDLE)
}

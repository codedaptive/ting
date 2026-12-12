use std::time::Duration;

#[derive(Debug, PartialEq, Eq)]
pub enum PingCheck {
    Wait(Duration),
    Send(String),
    Silent(String),
}

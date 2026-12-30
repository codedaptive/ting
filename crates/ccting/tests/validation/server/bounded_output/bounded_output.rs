// codechi:test rit
use super::try_bounded_output;
use std::process::{Command, Output};
use std::time::Duration;

pub(crate) fn bounded_output(
    command: &mut Command,
    input: Option<&[u8]>,
    limit: Duration,
) -> Output {
    try_bounded_output(command, input, limit).unwrap_or_else(|evidence| panic!("{evidence}"))
}

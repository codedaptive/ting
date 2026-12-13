//! `SYSTEMD_UNIT`: the systemd user unit of the login service (in a file of its own name, since `systemd_unit.rs`
//! holds the function that writes the unit).

/// The user unit's name, and its file name under `systemd/user`.
pub(crate) const SYSTEMD_UNIT: &str = "ccting.service";

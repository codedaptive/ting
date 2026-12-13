//! `launchd_domain`: the launchd domain a user's LaunchAgent is loaded in.

use cli_host_harness::InstallSystem;

/// `gui/<uid>`, the uid read from `id -u`: the domain `launchctl bootstrap`, `bootout` and `print` name.
pub(super) fn launchd_domain(system: &dyn InstallSystem) -> Result<String, String> {
    let uid = system.run("id", &["-u"]).map_err(|why| format!("cannot read the user id: {why}"))?;
    Ok(format!("gui/{}", uid.trim()))
}

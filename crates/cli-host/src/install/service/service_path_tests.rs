// codechi:test zit
use super::{service_manager::ServiceManager, service_path::service_path};
use std::path::{Path, PathBuf};

#[test]
fn zut_service_path_is_the_managers_user_file() {
    for (manager, xdg_config_home, expected) in [
        (ServiceManager::Launchd, None, "/home/u/Library/LaunchAgents/com.codedaptive.ccting.plist"),
        (ServiceManager::Launchd, Some("/cfg"), "/home/u/Library/LaunchAgents/com.codedaptive.ccting.plist"),
        (ServiceManager::Systemd, None, "/home/u/.config/systemd/user/ccting.service"),
        (ServiceManager::Systemd, Some(""), "/home/u/.config/systemd/user/ccting.service"),
        (ServiceManager::Systemd, Some("relative/cfg"), "/home/u/.config/systemd/user/ccting.service"),
        (ServiceManager::Systemd, Some("/cfg"), "/cfg/systemd/user/ccting.service"),
    ] {
        assert_eq!(service_path(manager, Path::new("/home/u"), xdg_config_home), PathBuf::from(expected), "{manager:?} {xdg_config_home:?}");
    }
}

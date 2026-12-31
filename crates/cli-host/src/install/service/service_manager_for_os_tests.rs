// codechi:test zit
use super::service_manager::ServiceManager;

#[test]
fn zut_for_os_names_the_login_service_manager() {
    for (os, expected) in [
        ("macos", Some(ServiceManager::Launchd)),
        ("linux", Some(ServiceManager::Systemd)),
        ("windows", None),
        ("freebsd", None),
    ] {
        assert_eq!(ServiceManager::for_os(os), expected, "{os}");
    }
}

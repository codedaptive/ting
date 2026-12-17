// codechi:test rit
mod integration {
    use super::super::super::{fake_install_system::FakeInstallSystem, item_kind::ItemKind, manifest_item::ManifestItem};
    use super::super::{remove_service::remove_service, service_manager::ServiceManager};
    use shared::test_support::TempDir;

    /// The content digest of the bytes `x`.
    const X_DIGEST: &str = "fnv1a64:af63f54c86021707";

    #[derive(Clone, Copy, Debug)]
    enum Case { Launchd, Systemd, SystemdNotLoaded, Changed }

    #[test]
    fn zit_remove_service_unloads_and_removes_only_what_install_placed() {
        for case in [Case::Launchd, Case::Systemd, Case::SystemdNotLoaded, Case::Changed] {
            let t = TempDir::new("remove-service");
            let manager = if matches!(case, Case::Launchd | Case::Changed) { ServiceManager::Launchd } else { ServiceManager::Systemd };
            let path = t.join("service-file");
            std::fs::write(&path, if matches!(case, Case::Changed) { "y" } else { "x" }).unwrap();
            let item = ManifestItem { digest: Some(X_DIGEST.into()), ..ManifestItem::new(ItemKind::Service, &path) };
            let mut system = FakeInstallSystem::new();
            if matches!(case, Case::SystemdNotLoaded) {
                system.fails = vec!["systemctl --user disable --now ccting.service".to_owned()];
            }
            let mut out = Vec::new();
            let result = remove_service(manager, &item, &system, &mut out);
            let out = String::from_utf8(out).unwrap();
            let (gone, calls, said): (bool, &[&str], &str) = match case {
                Case::Launchd => (true, &["id -u", "launchctl bootout gui/501/com.codedaptive.ccting"], "removed"),
                Case::Systemd => (true, &["systemctl --user disable --now ccting.service", "systemctl --user daemon-reload"], "removed"),
                Case::SystemdNotLoaded => {
                    (true, &["systemctl --user disable --now ccting.service", "systemctl --user daemon-reload"], "not loaded")
                }
                Case::Changed => (false, &[], "changed since install"),
            };
            assert_eq!(result, Ok(gone), "{case:?}");
            assert_eq!(system.lines(), calls, "{case:?}: calls");
            assert_eq!(path.exists(), !gone, "{case:?}: file");
            assert!(out.contains(said), "{case:?}: {said:?} not said in {out:?}");
        }
    }
}

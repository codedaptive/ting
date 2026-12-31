// codechi:test rit
mod integration {
    use super::super::super::{
        fake_install_system::FakeInstallSystem, file_has_digest::file_has_digest, install_manifest::InstallManifest, item_kind::ItemKind,
        manifest_item::ManifestItem,
    };
    use super::super::{launchd_plist::launchd_plist, register_service::register_service, service_manager::ServiceManager, systemd_unit::systemd_unit};
    use shared::test_support::TempDir;

    #[derive(Clone, Copy, Debug)]
    enum Case { LaunchdFresh, SystemdFresh, ForeignFile, StopFails, ServerRunning, ControlChar, ControlCharBinary, WriteFailsAfterStop, StartFailsAfterStop }

    #[test]
    fn zit_register_service_writes_records_stops_and_starts() {
        for case in [Case::LaunchdFresh, Case::SystemdFresh, Case::ForeignFile, Case::StopFails, Case::ServerRunning, Case::ControlChar, Case::ControlCharBinary, Case::WriteFailsAfterStop, Case::StartFailsAfterStop] {
            let t = TempDir::new("register-service");
            let state = if matches!(case, Case::ControlChar) { t.join("sta\nte") } else { t.join("state") };
            let binary = if matches!(case, Case::ControlCharBinary) { t.join("bin\nccting") } else { t.join("bin/ccting") };
            let manager = if matches!(case, Case::SystemdFresh) { ServiceManager::Systemd } else { ServiceManager::Launchd };
            let path = match manager {
                ServiceManager::Launchd => t.join("agents/com.codedaptive.ccting.plist"),
                ServiceManager::Systemd => t.join("agents/ccting.service"),
            };
            let stop = format!("stop {}", state.display());
            let mut system = FakeInstallSystem::new();
            match case {
                Case::ForeignFile => {
                    std::fs::create_dir(t.join("agents")).unwrap();
                    std::fs::write(&path, "mine").unwrap();
                }
                Case::StopFails => system.fails = vec![stop.clone()],
                Case::ServerRunning => system.running = Some(4242),
                Case::WriteFailsAfterStop => {
                    // The service file's parent is a file, so the write fails after the stop.
                    std::fs::write(t.join("agents"), "a file").unwrap();
                    system.running = Some(4242);
                }
                Case::StartFailsAfterStop => {
                    system.fails = vec![format!("launchctl bootstrap gui/501 {}", path.display())];
                    system.running = Some(4242);
                }
                Case::LaunchdFresh | Case::SystemdFresh | Case::ControlChar | Case::ControlCharBinary => {}
            }
            let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
            let mut out = Vec::new();
            let result = register_service(manager, &path, &binary, &state, &system, &mut manifest, &mut out);
            let out = String::from_utf8(out).unwrap();
            let launchd_start = [
                "id -u".to_owned(),
                "launchctl bootout gui/501/com.codedaptive.ccting".to_owned(),
                "launchctl enable gui/501/com.codedaptive.ccting".to_owned(),
                format!("launchctl bootstrap gui/501 {}", path.display()),
            ];
            let (calls, said): (Vec<String>, Vec<String>) = match case {
                Case::LaunchdFresh => (
                    [vec![stop.clone()], launchd_start.to_vec()].concat(),
                    vec![
                        format!("registered the login service com.codedaptive.ccting ({}); it runs the server and restarts it", path.display()),
                        "ccting daemon".to_owned(),
                        "launchctl print gui/501/com.codedaptive.ccting".to_owned(),
                    ],
                ),
                Case::SystemdFresh => (
                    vec![
                        stop.clone(),
                        "systemctl --user daemon-reload".to_owned(),
                        "systemctl --user enable ccting.service".to_owned(),
                        "systemctl --user restart ccting.service".to_owned(),
                    ],
                    vec![
                        format!("registered the login service ccting.service ({}); it runs the server and restarts it", path.display()),
                        "ccting daemon".to_owned(),
                        "systemctl --user status ccting".to_owned(),
                    ],
                ),
                Case::ForeignFile => (Vec::new(), vec![format!("skipped the login service: {} is there and install did not write it", path.display())]),
                Case::StopFails => (vec![stop.clone()], Vec::new()),
                Case::ControlChar | Case::ControlCharBinary => (Vec::new(), Vec::new()),
                Case::WriteFailsAfterStop => (vec![stop.clone()], vec!["stopped the detached server (pid 4242) so the login service runs the one server".to_owned()]),
                Case::ServerRunning | Case::StartFailsAfterStop => (
                    [vec![stop.clone()], launchd_start.to_vec()].concat(),
                    vec!["stopped the detached server (pid 4242) so the login service runs the one server".to_owned()],
                ),
            };
            assert_eq!(result.is_err(), matches!(case, Case::StopFails | Case::ControlChar | Case::ControlCharBinary | Case::WriteFailsAfterStop | Case::StartFailsAfterStop), "{case:?}: {result:?}");
            assert_eq!(system.lines(), calls, "{case:?}: calls");
            let named = match case {
                Case::ControlChar => Some("sta\\nte"),
                Case::ControlCharBinary => Some("bin\\nccting"),
                Case::WriteFailsAfterStop | Case::StartFailsAfterStop => Some("pid 4242"),
                _ => None,
            };
            if let Some(named) = named {
                assert!(result.as_ref().is_err_and(|why| why.contains(named)), "{case:?}: the error names {named:?}: {result:?}");
            }
            for line in said {
                assert!(out.contains(&line), "{case:?}: {line:?} not said in {out:?}");
            }
            if matches!(case, Case::ForeignFile) {
                assert_eq!(std::fs::read_to_string(&path).unwrap(), "mine");
            }
            if matches!(case, Case::ForeignFile | Case::StopFails | Case::ControlChar | Case::ControlCharBinary | Case::WriteFailsAfterStop) {
                assert_eq!(path.exists(), matches!(case, Case::ForeignFile), "{case:?}: file");
                // The item is recorded before its file is written, so a failed write leaves it recorded.
                let recorded: Vec<_> = manifest.items.iter().map(|item| (item.kind, &item.path)).collect();
                let expected = if matches!(case, Case::WriteFailsAfterStop) { vec![(ItemKind::Service, &path)] } else { Vec::new() };
                assert_eq!(recorded, expected, "{case:?}");
                continue;
            }
            let expected = match manager {
                ServiceManager::Launchd => launchd_plist(&binary, &state),
                ServiceManager::Systemd => systemd_unit(&binary, &state),
            };
            assert_eq!(std::fs::read_to_string(&path).unwrap(), expected, "{case:?}: file");
            let [dir, service] = &manifest.items[..] else { panic!("{case:?}: items {:?}", manifest.items) };
            assert_eq!(dir, &ManifestItem::new(ItemKind::Dir, &t.join("agents")), "{case:?}");
            assert_eq!((service.kind, &service.path, service.command.as_deref()), (ItemKind::Service, &path, Some(binary.to_str().unwrap())), "{case:?}");
            assert!(file_has_digest(&path, service.digest.as_deref()).unwrap(), "{case:?}: the recorded digest is not the file's");
        }
    }
}

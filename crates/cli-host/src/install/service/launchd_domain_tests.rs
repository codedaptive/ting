// codechi:test zit
mod integration {
    use super::super::super::fake_install_system::FakeInstallSystem;
    use super::super::launchd_domain::launchd_domain;

    #[test]
    fn zit_launchd_domain_is_the_users_gui_domain() {
        // (`id -u` fails, expected)
        for (fails, expected) in [(false, Ok("gui/501".to_owned())), (true, Err("cannot read the user id: failed".to_owned()))] {
            let system = FakeInstallSystem { fails: if fails { vec!["id -u".to_owned()] } else { Vec::new() }, ..FakeInstallSystem::new() };
            assert_eq!(launchd_domain(&system), expected);
            assert_eq!(system.lines(), ["id -u"]);
        }
    }
}

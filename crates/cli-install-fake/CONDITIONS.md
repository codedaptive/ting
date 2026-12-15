# cli-install-fake

- The idle installer passes the InstallSystem suite: tests/services.rs::idle_installation_services
- test_env starts noninteractive on Linux with a simulated user ID: tests/services.rs::environments_share_only_injected_state
- FakeInstallSystem::new initializes independent port records: tests/services.rs::environments_share_only_injected_state
- FakeInstallSystem::lines returns the operations shared by cloned handles: tests/services.rs::environments_share_only_injected_state
- A configured stop or command failure returns an error: tests/services.rs::environments_share_only_injected_state
- FakeInstallSystem shares Grok additions across clones: tests/services.rs::grok_updates_only_the_named_server
- Adding the same name updates its command: tests/services.rs::grok_updates_only_the_named_server
- Removal preserves other names: tests/services.rs::grok_updates_only_the_named_server
- Invalid Grok commands fail: tests/services.rs::grok_updates_only_the_named_server

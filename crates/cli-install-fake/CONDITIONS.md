# cli-install-fake

- The idle installer passes the InstallSystem suite: tests/services.rs::idle_installation_services
- test_env starts noninteractive on Linux with a simulated user ID: tests/services.rs::environments_share_only_injected_state
- FakeInstallSystem::new initializes independent port records: tests/services.rs::environments_share_only_injected_state
- FakeInstallSystem::lines returns the operations shared by cloned handles: tests/services.rs::environments_share_only_injected_state
- A configured stop or command failure returns an error: tests/services.rs::environments_share_only_injected_state

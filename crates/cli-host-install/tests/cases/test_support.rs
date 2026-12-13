use cli_host_harness::fake_install_system::FakeInstallSystem;
use cli_host_install::{install_command, uninstall_command};
use cli_host_harness::InstallEnv;
use shared::test_support::TempDir;
use cli_host_harness::fake_install_system::test_env;
use std::path::{Path, PathBuf};

/// `env` holds a clone of `system`, so a test reads the calls install made through `system`; `env.os` is "linux"
/// until a test sets it.
pub(super) struct Fixture { pub temp: TempDir, pub env: InstallEnv, pub system: FakeInstallSystem }

impl Fixture {
    pub fn new() -> Self {
        let temp = TempDir::new("install");
        let home = temp.join("home");
        let cwd = temp.join("project");
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(&cwd).unwrap();
        let current_exe = temp.join("source-ccting");
        std::fs::write(&current_exe, b"ccting executable bytes").unwrap();
        let system = FakeInstallSystem::new();
        let env = InstallEnv {
            path: Some(temp.join("synthetic-path").display().to_string()),
            system: Box::new(system.clone()),
            ..test_env(home, cwd, current_exe)
        };
        Self { temp, env, system }
    }
    pub fn home(&self, path: &str) -> PathBuf { self.env.home.join(path) }
    /// `rel` under the state dir the server of this fixture's environment uses by default.
    pub fn state(&self, rel: &str) -> PathBuf {
        ::server_host::daemon::default_state_dir(self.env.xdg_state_home.as_deref(), &self.env.home).join(rel)
    }
    pub fn dir(&self, path: &str) { std::fs::create_dir_all(self.home(path)).unwrap(); }
    pub fn write(&self, path: &str, text: &str) {
        let path = self.home(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    pub fn install(&self, args: &[&str], input: &str) -> (i32, String, String) { install(&self.env, args, input) }
    pub fn uninstall(&self, args: &[&str]) -> (i32, String, String) {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = uninstall_command(&owned(args), &self.env, &mut out, &mut err);
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }
}

fn owned(args: &[&str]) -> Vec<String> { args.iter().map(|s| (*s).to_owned()).collect() }
fn install(env: &InstallEnv, args: &[&str], input: &str) -> (i32, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = install_command(&owned(args), env, &mut input.as_bytes(), &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}
pub(super) fn read(path: impl AsRef<Path>) -> String { std::fs::read_to_string(path).unwrap() }

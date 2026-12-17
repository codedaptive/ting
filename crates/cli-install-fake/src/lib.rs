//! `FakeInstallSystem`: the `InstallSystem` tests inject; it records each call and touches nothing.

use cli_install_api::InstallSystem;
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

/// Each call is one line in `calls`: `pick <port_file>`, `stop <state_dir>`, or `<program> <args joined by spaces>`.
/// A `stop` or `run` call whose line is in `fails` returns Err("failed"); otherwise `pick_http_port` returns `port`,
/// `stop_server` returns `running`, and `run` returns "501\n" for `id -u` and models Grok MCP entries by name. Clones share `calls`, so a test keeps one to read them.
#[derive(Clone)]
pub struct FakeInstallSystem {
    pub calls: Rc<RefCell<Vec<String>>>,
    pub port: u16,
    ports: Rc<RefCell<std::collections::HashMap<PathBuf, u16>>>,
    pub running: Option<u32>,
    grok: Rc<RefCell<std::collections::BTreeMap<String, String>>>,
    pub fails: Vec<String>,
}

impl FakeInstallSystem {
    /// Start with no running server and an empty operation log.
    pub fn new() -> FakeInstallSystem {
        FakeInstallSystem { grok: Rc::default(), calls: Rc::default(), port: 47123, ports: Rc::default(), running: None, fails: Vec::new() }
    }

    /// The calls made so far, in order.
    pub fn lines(&self) -> Vec<String> {
        self.calls.borrow().clone()
    }
}

impl InstallSystem for FakeInstallSystem {
    fn pick_http_port(&self, port_file: &Path) -> std::io::Result<u16> {
        self.calls.borrow_mut().push(format!("pick {}", port_file.display()));
        Ok(*self.ports.borrow_mut().entry(port_file.into()).or_insert(self.port))
    }

    fn stop_server(&self, state_dir: &Path) -> Result<Option<u32>, String> {
        let line = format!("stop {}", state_dir.display());
        self.calls.borrow_mut().push(line.clone());
        if self.fails.contains(&line) {
            return Err("failed".to_owned());
        }
        Ok(self.running)
    }

    fn run(&self, program: &str, args: &[&str]) -> Result<String, String> {
        let line = std::iter::once(program).chain(args.iter().copied()).collect::<Vec<_>>().join(" ");
        self.calls.borrow_mut().push(line.clone());
        if self.fails.contains(&line) {
            return Err("failed".to_owned());
        }
        match program {
            "grok" => match args {
                ["mcp", "list"] => Ok(self.grok.borrow().iter()
                    .map(|(name, command)| format!("{name}: {command}\n")).collect()),
                ["mcp", "add", name, "--", command @ ..] if !command.is_empty() => {
                    self.grok.borrow_mut().insert(name.to_string(), command.join(" "));
                    Ok(String::new())
                }
                ["mcp", "remove", name] => {
                    self.grok.borrow_mut().remove(*name);
                    Ok(String::new())
                }
                _ => Err(format!("invalid grok command: {line}")),
            },
            "echo" => Ok(format!("{}\n", args.join(" "))),
            "false" => Err(format!("{line}: exit status 1")),
            "id" if args == ["-u"] => Ok("501\n".into()),
            _ => Ok(String::new()),
        }
    }
}

use cli_host_harness::InstallEnv;
use std::path::PathBuf;

/// An environment with a `FakeInstallSystem`, `os` "linux", no `PATH`, no variables set, and not interactive.
pub fn test_env(home: PathBuf, cwd: PathBuf, current_exe: PathBuf) -> InstallEnv {
    InstallEnv {
        home,
        path: None,
        xdg_state_home: None,
        state_dir_var: None,
        xdg_config_home: None,
        current_exe,
        cwd,
        interactive: false,
        os: "linux",
        system: Box::new(FakeInstallSystem::new()),
    }
}


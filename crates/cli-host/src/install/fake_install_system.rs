use super::install_system::InstallSystem;
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

#[derive(Clone)]
pub(crate) struct FakeInstallSystem {
    pub calls: Rc<RefCell<Vec<String>>>,
    pub port: u16,
    pub running: Option<u32>,
    pub outputs: Vec<(String, String)>,
    pub fails: Vec<String>,
}

impl FakeInstallSystem {
    pub(crate) fn new() -> FakeInstallSystem {
        FakeInstallSystem { calls: Rc::default(), port: 47123, running: None, outputs: Vec::new(), fails: Vec::new() }
    }

    pub(crate) fn lines(&self) -> Vec<String> {
        self.calls.borrow().clone()
    }
}

impl InstallSystem for FakeInstallSystem {
    fn pick_http_port(&self, port_file: &Path) -> std::io::Result<u16> {
        self.calls.borrow_mut().push(format!("pick {}", port_file.display()));
        Ok(self.port)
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
        if let Some((_, stdout)) = self.outputs.iter().find(|(call, _)| call == &line) {
            return Ok(stdout.clone());
        }
        Ok(if line == "id -u" { "501\n".to_owned() } else { String::new() })
    }
}

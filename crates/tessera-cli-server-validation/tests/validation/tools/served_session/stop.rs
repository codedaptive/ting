use super::*;

impl Drop for ServedSession {
    fn drop(&mut self) {
        let killed = match (self.launcher.try_wait(), self.launcher_pid()) {
            (Ok(None), Some(launcher)) => kill_children_of_stopped(launcher),
            // The launcher is gone, and with it the parent link: only server.pid names the server.
            _ => self
                .server
                .or_else(|| pid_in(&self.state.join("server.pid")))
                .filter(|&server| runs_ccting_under_test(server))
                .map(|server| {
                    kill_with_group(server);
                    vec![server]
                })
                .unwrap_or_default(),
        };
        // A stopped process still dies of SIGKILL; a reaped Child is safe to kill again.
        let _ = self.launcher.kill();
        let _ = self.launcher.wait();
        let _ = wait_for(|| (!killed.iter().any(|&pid| alive(pid) || alive(-pid))).then_some(()));
    }
}

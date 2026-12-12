use super::Session;
use ::server_core::savings::HostSavings;

impl Session {
    pub(super) fn savings(&self, env: &dyn Fn(&str) -> Option<String>) -> HostSavings {
        HostSavings::from_env(
            self.engine.savings_dir.clone(),
            &|name| match name {
                "CODETEAM_SESSION" => Some(self.savings_session.clone()),
                "CCTING_TOKENS_SAVED" => self.savings_tokens_env.clone(),
                _ => env(name),
            },
            self.credited.clone(),
            &mut std::io::stderr(),
        )
    }
}

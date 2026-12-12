use super::Session;
use ::server_core::savings::HostSavings;
use std::io::Write;
use std::path::Path;
use std::sync::Mutex;

static LAST: Mutex<Option<String>> = Mutex::new(None);

impl Session {
    pub(super) fn savings(
        &self,
        env: &dyn Fn(&str) -> Option<String>,
        home: Option<&Path>,
    ) -> HostSavings {
        let mut warning = Vec::new();
        let savings = HostSavings::from_env(
            self.engine.savings_dir.clone(),
            &|name| match name {
                "CODETEAM_SESSION" => Some(self.savings_session.clone()),
                "CCTING_TOKENS_SAVED" => self.savings_tokens_env.clone(),
                _ => env(name),
            },
            home,
            self.credited.clone(),
            &mut warning,
        );
        warn_once(&LAST, &warning, &mut std::io::stderr());
        savings
    }
}

pub(super) fn warn_once(last: &Mutex<Option<String>>, warning: &[u8], out: &mut dyn Write) {
    if warning.is_empty() {
        return;
    }
    let mut last = last.lock().unwrap_or_else(|error| error.into_inner());
    if last.as_deref().map(str::as_bytes) != Some(warning) && out.write_all(warning).is_ok() {
        *last = Some(String::from_utf8_lossy(warning).into_owned());
    }
}

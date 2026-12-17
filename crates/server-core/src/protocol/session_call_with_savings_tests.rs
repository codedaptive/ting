// codechi:test rit
use super::SessionCall;
use crate::allowlist::ToolAllowlist;
use crate::savings::SavingsSession;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

struct FakeSavings(Mutex<Vec<(PathBuf, String, u64, u64)>>);

impl SavingsSession for FakeSavings {
    fn counts(&self) -> bool {
        true
    }
    fn line_on(&self) -> bool {
        false
    }
    fn credit(&self, files: &[(String, String)]) -> Vec<String> {
        files.iter().take(1).map(|(path, _)| path.clone()).collect()
    }
    fn record(&self, folder: &Path, verb: &str, output_tokens: u64, baseline_tokens: u64) {
        let line = (folder.to_path_buf(), verb.to_owned(), output_tokens, baseline_tokens);
        self.0.lock().unwrap().push(line);
    }
}

#[test]
fn carries_the_supplied_savings_and_preserves_the_session_context() {
    let state = Mutex::new(None);
    let allowlist = ToolAllowlist { names: None, told: false };
    let fake = FakeSavings(Mutex::new(Vec::new()));
    let root = Path::new("/cli/root");
    for has_builder in [false, true] {
        let call = SessionCall::new(&state, has_builder, &allowlist)
            .with_cli_index_root(root)
            .with_cli_folder(Some("/data"))
            .with_savings(&fake);
        assert!(std::ptr::eq(call.session_state, &state));
        assert_eq!(call.has_builder, has_builder);
        assert!(std::ptr::eq(call.allowlist, &allowlist));
        assert_eq!(call.cli_index_root, Some(Path::new("/cli/root")));
        assert_eq!(call.cli_folder, Some("/data"));
        let savings = call.savings.unwrap();
        let lent = savings as *const dyn SavingsSession as *const ();
        assert!(std::ptr::eq(lent, &fake as *const _ as *const ()));
        savings.record(Path::new("/project"), "explore", 40, 300);
    }
    let expected = (PathBuf::from("/project"), "explore".to_owned(), 40, 300);
    assert_eq!(*fake.0.lock().unwrap(), [expected.clone(), expected]);
}

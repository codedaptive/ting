use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tool_protocol::SavingsSession;

#[derive(Default)]
pub(super) struct Account {
    counted: bool,
    visible: bool,
    seen: Mutex<HashSet<(String, String)>>,
    answers: Mutex<Vec<(PathBuf, String, u64, u64)>>,
}

impl SavingsSession for Account {
    fn counts(&self) -> bool {
        self.counted
    }

    fn line_on(&self) -> bool {
        self.visible
    }

    fn credit(&self, files: &[(String, String)]) -> Vec<String> {
        let mut seen = self.seen.lock().unwrap();
        files
            .iter()
            .filter(|pair| seen.insert((*pair).clone()))
            .map(|pair| pair.0.clone())
            .collect()
    }

    fn record(&self, folder: &Path, verb: &str, output_tokens: u64, baseline_tokens: u64) {
        self.answers
            .lock()
            .unwrap()
            .push((folder.to_owned(), verb.into(), output_tokens, baseline_tokens));
    }
}

#[test]
fn switches() {
    for counted in [false, true] {
        for visible in [false, true] {
            let account = Account {
                counted,
                visible,
                ..Account::default()
            };
            let session: &dyn SavingsSession = &account;
            assert_eq!((session.counts(), session.line_on()), (counted, visible));
        }
    }
}

fn credit_contract(session: &dyn SavingsSession) {
    let files = [("b".into(), "1".into()), ("a".into(), "1".into())];
    assert!(session.credit(&[]).is_empty());
    assert_eq!(session.credit(&files), ["b", "a"]);
    assert!(session.credit(&files).is_empty());
    assert_eq!(session.credit(&[("a".into(), "2".into())]), ["a"]);
}

#[test]
fn credits() {
    credit_contract(&Account {
        counted: true,
        ..Account::default()
    });
}

#[test]
fn records() {
    let account = Account::default();
    let session: &dyn SavingsSession = &account;
    let folder = Path::new("/repo");
    session.record(folder, "search", 1, 2);
    session.record(folder, "node", 0, 0);
    assert_eq!(
        *account.answers.lock().unwrap(),
        [
            (folder.to_owned(), "search".into(), 1, 2),
            (folder.to_owned(), "node".into(), 0, 0),
        ]
    );
}

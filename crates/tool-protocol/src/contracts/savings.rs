use crate::SavingsSession;
use std::path::{Path, PathBuf};

/// Check an empty account, including the history visible to its owner after two answers.
pub fn savings_session(
    session: &dyn SavingsSession,
    counted: bool,
    visible: bool,
    records: impl FnOnce() -> Vec<(PathBuf, String, u64, u64)>,
) {
    assert_eq!((session.counts(), session.line_on()), (counted, visible));
    if counted {
        let files = [("b".into(), "1".into()), ("a".into(), "1".into())];
        assert!(session.credit(&[]).is_empty());
        assert_eq!(session.credit(&files), ["b", "a"]);
        assert!(session.credit(&files).is_empty());
        assert_eq!(session.credit(&[("a".into(), "2".into())]), ["a"]);
        let batch: Vec<_> = (0..8).map(|n| (n.to_string(), "1".into())).collect();
        assert_eq!(session.credit(&batch), ["0", "1", "2", "3", "4", "5", "6", "7"]);
        let pair = ("new".into(), "hash".into());
        assert_eq!(session.credit(&[pair.clone(), pair]), ["new"]);
    }
    let folder = Path::new("/repo");
    session.record(folder, "search", 1, 2);
    session.record(folder, "node", 0, 0);
    assert_eq!(
        records(),
        [
            (folder.to_owned(), "search".into(), 1, 2),
            (folder.to_owned(), "node".into(), 0, 0)
        ]
    );
}

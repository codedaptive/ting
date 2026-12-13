use savings_fake::TestSavings;
use tool_protocol::{contracts::savings_session, SavingsSession};

#[test]
fn accounts() {
    for visible in [false, true] {
        for counted in [false, true] {
            let mut account = TestSavings::new(visible);
            assert!(account.counts());
            assert_eq!(account.line_on(), visible);
            assert!(account.credits.lock().unwrap().is_empty());
            assert!(account.records.lock().unwrap().is_empty());
            account.counted = counted;
            savings_session(&account, counted, visible, || account.records.lock().unwrap().clone());
        }
    }
}

#[test]
fn request_history() {
    let account = TestSavings::default();
    assert!(!account.counts() && !account.line_on());
    let files = vec![("src/a".into(), "1".into()), ("src/b".into(), "2".into())];
    account.credit(&[]);
    account.credit(&files);
    account.credit(&files);
    assert_eq!(*account.credits.lock().unwrap(), [vec![], files.clone(), files]);
}

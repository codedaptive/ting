use tool_protocol::contracts::{savings_session, TestSavings};

#[test]
fn accounts() {
    for counted in [false, true] {
        for visible in [false, true] {
            let mut account = TestSavings::new(visible);
            assert!(account.counted && account.records.lock().unwrap().is_empty());
            account.counted = counted;
            savings_session(&account, counted, visible, || account.records.lock().unwrap().clone());
        }
    }
}

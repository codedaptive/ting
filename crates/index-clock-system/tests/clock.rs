use index_clock_system::SystemClock;

#[test]
fn clock_contract() {
    index_clock_api::contracts::check(|| Box::new(SystemClock::new()), false);
}

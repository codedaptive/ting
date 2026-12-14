use index_clock_memory::VirtualClock;

#[test]
fn clock_contract() {
    index_clock_api::contracts::check(|| Box::new(VirtualClock::new()), true);
}

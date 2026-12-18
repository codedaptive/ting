// codechi:test zit
use super::real_machine::RealMachine;
use ::builder::BuilderMachine;

#[test]
fn zit_real_machine_reports_cores_and_resident_memory() {
    assert!(RealMachine.cores() >= 1);
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    assert!(RealMachine.resident_memory() > 0);
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    assert_eq!(RealMachine.resident_memory(), 0);
}

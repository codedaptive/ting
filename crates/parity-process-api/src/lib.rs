//! Process table for the Node parity harness. The interface is defined in table.mjs.

/// Check a Node fixture that supplies a process table, a live PID and an exit observer.
#[cfg(feature = "contracts")]
pub fn check_process_table(fixture: &str) {
    let script = format!("{fixture}\n{}", include_str!("contract.mjs"));
    let output = std::process::Command::new("node")
        .args(["--input-type=module", "-e", &script])
        .output()
        .expect("node runs");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

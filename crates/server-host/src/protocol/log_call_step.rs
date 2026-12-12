use serde_json::Value;
use std::io::Write;

pub fn log_call_step(out: &mut dyn Write, now_ms: i64, id: &Value, method: &str, step: &str) {
    let _ = writeln!(
        out,
        "[Ting daemon] {} call {id} {method} {step}",
        shared::iso_utc(now_ms)
    );
}

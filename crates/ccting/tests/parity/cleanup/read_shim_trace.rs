//! Bounded stage evidence for assertions and panic diagnostics. Only stage names, invocation numbers, hold selections
//! and real-ps latency are written by the fixture. Missing stages identify the last recorded boundary, not its cause.
use std::fs::File;
use std::io::Read;
use std::path::Path;

// Enough for 25 complete four-line invocations at the 80-byte line bound, without an unbounded receipt on failure.
const MAX_TRACE_BYTES: usize = 8192;

pub fn read_shim_trace(root: &Path) -> String {
    let Ok(file) = File::open(root.join("shim/trace.log")) else {
        return "<no readable shim/trace.log: wrapper entry not observed>".to_string();
    };
    let mut bytes = Vec::new();
    if file.take(8193).read_to_end(&mut bytes).is_err() {
        return "<shim/trace.log read failed>".to_string();
    }
    if bytes.is_empty() {
        return "<empty shim/trace.log: no stages observed>".to_string();
    }
    let truncated = bytes.len() > MAX_TRACE_BYTES;
    bytes.truncate(MAX_TRACE_BYTES);
    let mut trace =
        String::from_utf8(bytes).unwrap_or_else(|_| "<non-UTF-8 shim/trace.log>".to_string());
    if truncated {
        trace.push_str("\n<trace truncated after 8192 bytes>\n");
    }
    trace
}

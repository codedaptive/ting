use serde_json::Value;
use std::io::Write;
use std::path::Path;
use std::time::Duration;

pub(super) fn call_wait_record(out: &mut dyn Write, id: &Value, root: &Path, waited: Duration) {
    let _ = out.write_all(
        format!(
            "call-wait call={id} folder={folder} cause=head-sync job=- waited_ms={waited_ms}\n",
            folder = root.display().to_string().replace('\n', "\\n").replace('\r', "\\r"),
            waited_ms = waited.as_millis(),
        )
        .as_bytes(),
    );
}

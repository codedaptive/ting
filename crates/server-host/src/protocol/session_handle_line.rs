//! `Session::handle_line`: one line of the wire in, at most one line out.

use super::Session;

impl Session {
    /// The reply to one newline-delimited JSON-RPC 2.0 line (compact JSON, no newline), or None when the
    /// line gets none. As the fork's transport: a blank line is skipped; a line that is not JSON gets a parse
    /// error and one that is not a JSON-RPC 2.0 message an invalid-request error, both with a null id; a
    /// response from the client (an id with a result or an error, no method) is not answered, since this
    /// server sends no requests of its own. A message with an `id` key is a request and its id is echoed as
    /// given; one without is a notification and is never answered. The notification lines a request sends ahead of
    /// its reply (`handle_line_with_events`) are dropped.
    pub fn handle_line(&self, line: &str) -> Option<String> {
        self.handle_line_with_events(line, &mut |_| {})
    }
}

impl ccsrv_mcp::LineHandler for Session {
    fn handle_line(&self, line: &str) -> Option<String> {
        Session::handle_line(self, line)
    }
}

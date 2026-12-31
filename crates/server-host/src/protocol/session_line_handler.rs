use super::Session;

impl ccsrv_mcp::LineHandler for Session {
    fn handle_line(&self, line: &str) -> Option<String> {
        Session::handle_line(self, line)
    }
}

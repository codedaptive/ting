use super::{serve_lines_with_drain, Session};
use ccsrv_daemon::Drain;
use std::io::{self, BufRead, Write};

pub fn serve_lines(
    session: &Session,
    input: impl BufRead,
    output: impl Write + Send,
) -> io::Result<()> {
    serve_lines_with_drain(session, input, output, Drain::new(), None)
}

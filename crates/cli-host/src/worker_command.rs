use std::io::{Read, Write};

pub fn worker_command<R: Read + Send + 'static, W: Write + Send + 'static>(stdin: R, stdout: W) -> i32 {
    ::builder_process::run_worker(stdin, stdout)
}

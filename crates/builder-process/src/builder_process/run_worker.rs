use super::{run_worker_with, WorkerHooks};
use std::io::{Read, Write};

pub fn run_worker<R: Read + Send + 'static, W: Write + Send + 'static>(stdin: R, stdout: W) -> i32 {
    run_worker_with(stdin, stdout, WorkerHooks::default())
}

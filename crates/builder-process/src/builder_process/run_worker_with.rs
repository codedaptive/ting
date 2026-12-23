use super::serve::serve;
use super::WorkerHooks;
use std::io::{Read, Write};

pub fn run_worker_with<R: Read + Send + 'static, W: Write + Send + 'static>(
    stdin: R,
    stdout: W,
    hooks: WorkerHooks,
) -> i32 {
    serve(stdin, stdout, hooks, ::index::build_project_index, || std::process::exit(0))
}

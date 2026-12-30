#[cfg(unix)]
mod raise_open_files;

use std::sync::Arc;

fn main() {
    #[cfg(unix)]
    raise_open_files::raise_open_files();
    let _ = store::sqlite_memstatus_off();
    std::process::exit(::cli::run(Arc::new(::source_files::DiskFileSource), std::env::args().skip(1).collect()));
}

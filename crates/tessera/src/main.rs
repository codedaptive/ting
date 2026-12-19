#[cfg(unix)]
mod raise_open_files;

fn main() {
    #[cfg(unix)]
    raise_open_files::raise_open_files();
    let _ = store::sqlite_memstatus_off();
    std::process::exit(::cli::run(std::env::args().skip(1).collect()));
}

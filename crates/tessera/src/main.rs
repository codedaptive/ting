fn main() {
    let _ = store::sqlite_memstatus_off();
    std::process::exit(::cli::run(std::env::args().skip(1).collect()));
}

//! Run the real builder with the watcher disabled. Use a native launcher
//! so the test recorder can trace the child on macOS.
#[cfg(unix)]
fn main() {
    use std::os::unix::process::CommandExt;

    let cli = std::env::current_exe().unwrap().with_file_name("ccting-accept");
    let error = std::process::Command::new(cli)
        .args(std::env::args_os().skip(1))
        .env("CCTING_NO_WATCH", "1")
        .exec();
    panic!("starting the test builder: {error}");
}

#[cfg(not(unix))]
fn main() {
    unreachable!("the builder-launcher fixtures require Unix");
}

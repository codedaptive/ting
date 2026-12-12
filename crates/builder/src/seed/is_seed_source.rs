pub fn is_seed_source(
    has_database: bool,
    initialized: bool,
    rebuild_held: bool,
    rebuild_pid_file: bool,
    overlay: bool,
    complete: bool,
) -> bool {
    has_database && initialized && !rebuild_held && !rebuild_pid_file && !overlay && complete
}

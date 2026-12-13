use super::*;

/// Whether a builder may take the queue of `state_dir`: `<state_dir>/ccting-builder.drain.lease` is absent,
/// unreadable or unparseable, or its heartbeat is more than `BUILDER_LEASE_TTL` old. It mirrors `BuilderLease::take`
/// on QueueKit's `DrainLease`: the same file (`<owner>\n<epoch seconds>`) and its rule for a foreign owner.
pub fn queue_lease_free(state_dir: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(state_dir.join(QUEUE_LEASE_FILE)) else { return true };
    let Some(Ok(at)) = text.splitn(2, '\n').nth(1).map(|line| line.trim().parse::<f64>()) else { return true };
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64();
    now - at > ::builder_queue::BUILDER_LEASE_TTL.as_secs_f64()
}

/// The lines of `<state_dir>/builder.log`.
pub fn builder_log(state_dir: &Path) -> Vec<String> {
    std::fs::read_to_string(state_dir.join("builder.log")).unwrap_or_default().lines().map(str::to_string).collect()
}

/// Whether `builder.log` says a job of `kind` on `root` ended ok.
pub fn job_ended_ok(state_dir: &Path, kind: &str, root: &str) -> bool {
    builder_log(state_dir).iter().any(|l| l.ends_with(&format!(" job end {kind} {root} ok")))
}

/// The pid `writer.pid` of `root` names, if any.
pub fn writer_pid(root: &Path) -> Option<u32> {
    read_writer_lock(root, WRITER_LOCK_FILE).map(|w| w.pid)
}

/// The pid `<state_dir>/builder.pid` names, if any.
pub fn builder_pid_file(state_dir: &Path) -> Option<u64> {
    let text = std::fs::read_to_string(state_dir.join("builder.pid")).ok()?;
    serde_json::from_str::<serde_json::Value>(&text).ok()?["pid"].as_u64()
}

/// A large cold-build fixture, sized to keep the real builder busy through a signal.
pub fn big_cold_build_fixture(repo: &Path) {
    for n in 0..2_000 {
        crate::support::write(repo, &format!("src/m{n}.rs"), &format!("pub fn f{n}() {{ g{n}(); }}\npub fn g{n}() {{}}\n"));
    }
}

/// Cold-builds `repo` into its own index in this process.
pub fn index(repo: &Path) {
    let store = Store::open_writer(&database_path(repo)).unwrap();
    let options = ::index_types::IndexOptions::default();
    ::index_build::index_repo(repo, &store, &options, &mut ::index_search::NoSearchSink, &mut |_| {}, None).unwrap();
    store.close().unwrap();
}

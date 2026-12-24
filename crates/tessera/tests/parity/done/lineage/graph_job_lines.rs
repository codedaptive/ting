const PREPARE_GRAPH: &str = "prepare-graph";
const OWN_SYNC_KINDS: [&str; 3] = ["sync", "watch-sync", "catch-up"];
const FOLDER_KINDS: [&str; 6] = ["sync", "catch-up", "watch-sync", "seed", "cold-build", "open"];

pub fn graph_job_lines(log: &str, parent_root: &str) -> (Vec<String>, Vec<String>, Vec<String>) {
    let parent = last_two(parent_root);
    let mut prepare = Vec::new();
    let mut own_syncs = Vec::new();
    let mut faults = Vec::new();
    for line in log.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let [_, "job", "start", kind, root, ..] = fields.as_slice() else { continue };
        if *kind == PREPARE_GRAPH {
            prepare.push(line.to_owned());
        } else if OWN_SYNC_KINDS.contains(kind) && last_two(root) == parent {
            own_syncs.push(line.to_owned());
        } else if FOLDER_KINDS.contains(kind) {
            faults.push(line.to_owned());
        }
    }
    (prepare, own_syncs, faults)
}

fn last_two(path: &str) -> Vec<&str> {
    path.trim_end_matches('/').rsplit('/').take(2).collect()
}

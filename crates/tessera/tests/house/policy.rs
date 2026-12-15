//! The exceptions to the table are named pairs. An implementation cannot consume an unrelated API.

pub(super) const PROGRAMS: &[&str] = &[
    "ccting", "tessera-cli-server-validation", "tessera-explore", "tessera-parity",
    "tessera-resolve", "tessera-sync", "tessera-tools",
];

const STAND_INS: &[&str] = &[
    "blast-store-fake", "cli-hook-fake", "cli-install-fake", "cli-request-fake", "explore-fixtures",
    "explore-render-fixtures", "extract-golden", "extract-probes", "graph-memory", "index-clock-memory",
    "index-pool-memory", "parity-process-fake", "project-fake", "resolve-context-memory",
    "resolve-language-fake", "resolve-test-project", "root-memory", "savings-fake", "search-fixture",
    "search-memory", "search-sink-fake", "server-builder-fake", "server-pin-fake", "server-tool-fake", "source-memory",
    "tool-orphans-fake", "vcs-fake",
];

fn implements(owner: &str, api: &str) -> bool {
    matches!((owner, api),
        ("blast-store-fake", "blast-store-api")
        | ("cli-hook-fake", "cli-hook-api")
        | ("cli-install-fake", "cli-install-api")
        | ("cli-request-fake" | "server-host-control", "cli-request-api")
        | ("extract-probes", "extract-base-context")
        | ("graph-memory" | "project-fake" | "store-handle" | "store-overlay" | "search-fixture", "graph-api")
        | ("graph-memory" | "graph-store", "graph-reader")
        | ("index-clock-memory" | "index-clock-system", "index-clock-api")
        | ("index-pool-memory", "index-pool-api")
        | ("resolve-base-store" | "resolve-context-memory", "resolve-base-model")
        | ("resolve-language-fake", "resolve-language-api")
        | ("root-memory" | "server-core-projects", "root-api")
        | ("search-memory" | "tool-support-project", "search-api")
        | ("search-writer" | "search-sink-fake", "search-sink-api")
        | ("search-reader" | "search-fixture", "search-corpus-api")
        | ("server-builder-fake" | "server-host-builder", "server-builder-api")
        | ("server-host-pinned" | "server-pin-fake", "server-pin-api")
        | ("source-files" | "source-memory", "source-api")
        | ("tool-orphans-fake" | "tool-orphans-io" | "tool-orphans-store", "tool-orphans-model")
        | ("project-fake" | "savings-fake" | "server-core-projects" | "server-savings"
            | "server-tool-fake" | "tool-support-project", "tool-protocol")
    )
}

pub(super) fn permits(
    owner: &str, from: &str, target: &str, to: &str, dev: bool, contracts: bool,
) -> bool {
    if contracts && !dev {
        return false;
    }
    if STAND_INS.contains(&target) || target == "vcs-contract" {
        return dev;
    }
    if dev && (owner == target || contracts && (to == "interface" || matches!(target, "graph-lookup" | "resolve-synthesis-graph"))) {
        return true;
    }
    match from {
        "data" => false,
        "pure" | "interface" => to == "data",
        "logic" => matches!(to, "data" | "pure" | "interface"),
        "implementation" => matches!(to, "data" | "pure") || to == "interface" && implements(owner, target),
        "program" => true,
        _ => panic!("unknown kind {from}"),
    }
}

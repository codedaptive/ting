//! One botlink call per served row, including all six blast queries, suspects
//! and each fresh variant. Only the latter add fresh: true to the plain arguments.
use serde_json::json;
use super::query_mapping_tests::assert_maps;

const MOD_RS: &str = "apps/mootx01/rust/src/commands/mod.rs";
const CODEX_MEMORY: &str = "apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift";

#[test]
fn mcp_rows() {
    let kit = "packages/kits/QueueKit";
    let code = |symbol: &str| json!({"symbol": symbol, "includeCode": true});
    let rows = [
        ("node", "codex-memory-store", code("CodexMemoryStore")),
        ("node", "mcp-client", code("McpClient")),
        ("node", "dispatch-in-file", json!({"symbol": "dispatch", "file": MOD_RS, "includeCode": true})),
        ("node", "commands-mod-symbols", json!({"file": MOD_RS, "symbolsOnly": true})),
        ("node", "commands-mod-lines", json!({"file": MOD_RS, "offset": 20, "limit": 40})),
        ("node", "codex-memory-store.checkpoint", json!({"symbol": "CodexMemoryStore", "includeCode": true, "checkpoint": true})),
        ("search", "memory-store", json!({"query": "MemoryStore", "limit": 10})),
        ("search", "insert-entry-methods", json!({"query": "insertEntry", "kind": "method"})),
        ("search", "daemon-http", json!({"query": "DaemonHttp", "limit": 5})),
        ("search", "memory-store.checkpoint", json!({"query": "MemoryStore", "limit": 10, "checkpoint": true})),
        ("callers", "insert-entry", json!({"symbol": "insertEntry", "limit": 10})),
        ("callers", "dispatch", json!({"symbol": "dispatch", "file": MOD_RS})),
        ("callers", "insert-entry.checkpoint", json!({"symbol": "insertEntry", "limit": 10, "checkpoint": true})),
        ("callees", "dispatch", json!({"symbol": "dispatch", "file": MOD_RS})),
        ("callees", "insert-entry", json!({"symbol": "insertEntry", "limit": 10})),
        ("impact", "codex-memory-store", json!({"symbol": "CodexMemoryStore"})),
        ("impact", "dispatch-depth1", json!({"symbol": "dispatch", "file": MOD_RS, "depth": 1})),
        ("impact", "codex-memory-store.checkpoint", json!({"symbol": "CodexMemoryStore", "checkpoint": true})),
        ("files", "queuekit-flat", json!({"path": kit, "format": "flat"})),
        ("files", "queuekit-grouped", json!({"path": kit, "format": "grouped"})),
        ("files", "rust-cli-tree", json!({"path": "apps/mootx01/rust", "format": "tree"})),
        ("files", "command-pattern", json!({"path": "apps/mootx01", "pattern": "**/*Command.swift", "format": "flat"})),
        ("status", "text", json!({})),
        ("explore", "codex-memory-file", json!({"query": CODEX_MEMORY, "maxFiles": 1})),
        ("explore", "outbox-insert", json!({"query": "how does the outbox store insert entries", "maxFiles": 3})),
        ("explore", "mcp-client", json!({"query": "McpClient DaemonHttp", "maxFiles": 2})),
        ("explore", "codex-memory-file.checkpoint", json!({"query": CODEX_MEMORY, "maxFiles": 1, "checkpoint": true})),
        ("grep", "codex-memory-store", json!({"pattern": "CodexMemoryStore", "in": "apps/mootx01"})),
        ("grep", "fn-dispatch-fixed", json!({"pattern": "fn dispatch(", "fixed": true})),
        ("grep", "insert-entry-icase", json!({"pattern": "insertentry", "ignore_case": true, "in": "packages/kits/ConvergenceKit"})),
        ("grep", "insert-entry-strict", json!({"pattern": "insertEntry", "strict": true, "in": "packages/kits"})),
        ("grep", "outbox-json", json!({"pattern": "OutboxStore", "json": true, "in": "packages/kits/ConvergenceKit/Sources"})),
        ("blast", "base", json!({"base": "df3fc8295"})),
        ("blast", "base-depth1", json!({"base": "df3fc8295", "depth": 1})),
        ("blast", "base-strict", json!({"base": "df3fc8295", "strict": true})),
        ("blast", "near-base-json", json!({"base": "c4374d046", "format": "json"})),
        ("blast", "base-markdown", json!({"base": "df3fc8295", "format": "markdown"})),
        ("blast", "last-commit", json!({})),
        ("orphans", "base", json!({"base": "df3fc8295"})),
        ("orphans", "base-json", json!({"base": "df3fc8295", "format": "json"})),
        ("orphans", "older-base", json!({"base": "327bdf570"})),
        ("search", "memory-store.fresh", json!({"query": "MemoryStore", "limit": 10, "fresh": true})),
        ("node", "codex-memory-store.fresh", json!({"symbol": "CodexMemoryStore", "includeCode": true, "fresh": true})),
        ("callers", "insert-entry.fresh", json!({"symbol": "insertEntry", "limit": 10, "fresh": true})),
        ("callees", "dispatch.fresh", json!({"symbol": "dispatch", "file": MOD_RS, "fresh": true})),
        ("impact", "codex-memory-store.fresh", json!({"symbol": "CodexMemoryStore", "fresh": true})),
        ("explore", "codex-memory-file.fresh", json!({"query": CODEX_MEMORY, "maxFiles": 1, "fresh": true})),
        ("suspects", "top10", json!({"limit": 10})),
        ("suspects", "top5-edges2", json!({"limit": 5, "maxEdgesPerTarget": 2})),
        ("suspects", "top5-json", json!({"limit": 5, "format": "json"})),
    ];
    let named = rows.into_iter().map(|(tool, id, args)| (format!("{tool}/{id}"), (tool, id, args)));
    crate::cases::check(6, named, |(tool, id, args)| assert_maps(tool, id, args));
}

use crate::answer_key::AnswerKey;
use crate::core_tool::core_tool;

fn zut_core_tool() {
    for (tool, query, want) in [
        ("node", "codex-memory-store", Some("definition")),
        ("node", "commands-mod-symbols", Some("definition")),
        ("node", "commands-mod-lines", None),
        ("node", "file-lines.fresh", None),
        ("search", "memory-store.checkpoint", Some("definition")),
        ("callers", "insert-entry.fresh", Some("callers")),
        ("callees", "dispatch", Some("callees")),
        ("impact", "dispatch-depth1", Some("reach")),
        ("blast", "base-markdown", Some("reach")),
        ("explore", "x", None),
        ("context", "x", None),
        ("status", "text", None),
        ("files", "x", None),
        ("grep", "x", None),
        ("orphans", "x", None),
        ("suspects", "x", None),
        ("checkpoint", "plain", None),
        ("index", "build", None),
        ("scenarios", "idle-close", None),
        ("unknown", "x", None),
    ] {
        assert_eq!(core_tool(&AnswerKey::new(tool, query)), want, "{tool}/{query}");
    }
}

case_table! {
    zut_core_tool,
}

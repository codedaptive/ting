//! The output text strips: Tessera's rule 45, 47, 49 and 53 text normalises to the fork's answer, and
//! nothing else changes.
use crate::normalise_text::normalise_text;
use crate::output_text_strips::output_text_strips;

const ORPHANS_TESSERA: &str = concat!(
    "orphans — a1...HEAD (merge base a1)\n\n",
    "symbols with no callers found (1)\n- f (function) - src/a.rs:3\n\n",
    "symbols with no callers found unless the guess is right (0)\n\n",
    "excluded: test 1, implementation 0, constructor 0, entry 0\nadded symbols: 2\n",
    "checked: functions, methods and types; variables, constants and fields are not (their reads are under-edged)\n",
    "May be missing edges: 3 unresolved references named parse\n--- exit 0 ---\n",
);
const ORPHANS_STATE: &str = concat!(
    "orphans — a1...HEAD (merge base a1)\n\n",
    "symbols with no callers found (1)\n- f (function) - src/a.rs:3\n\n",
    "symbols with no callers found unless the guess is right (0)\n\n",
    "excluded: test 1, implementation 0, constructor 0, entry 0\nadded symbols: 2\n",
    "checked: functions, methods and types; variables, constants and fields are not (their reads are under-edged)\n",
    "Complete.\nStale: src/a.rs\nIndex: a1 write 3\n--- exit 0 ---\n",
);
const ORPHANS_FORK: &str = concat!(
    "orphans — a1...HEAD (merge base a1)\n\n",
    "orphaned (1)\n- f (function) - src/a.rs:3\n\n",
    "orphaned unless the guess is right (0)\n\n",
    "excluded: test 1, implementation 0, constructor 0, entry 0\nadded symbols: 2\n",
    "checked: functions, methods and types; variables, constants and fields are not (their reads are under-edged)\n",
    "--- exit 0 ---\n",
);
const ORPHANS_JSON_TESSERA: &str = concat!(
    "{\n  \"added\": 46,\n  \"orphans\": [],\n  \"searchUnread\": 0,\n",
    "  \"completeness\": {\n    \"complete\": false,\n    \"reasons\": [\n      {\n",
    "        \"kind\": \"unresolved\",\n        \"detail\": \"3 unresolved references named parse\"\n",
    "      }\n    ]\n  }\n}\n--- exit 0 ---\n",
);
const ORPHANS_JSON_FORK: &str = "{\n  \"added\": 46,\n  \"orphans\": [],\n  \"searchUnread\": 0\n}\n--- exit 0 ---\n";
// Orphans JSON as tools print it now: `completeness`, then `indexState` and `staleFiles`.
const ORPHANS_JSON_STATE: &str = concat!(
    "{\n  \"added\": 46,\n  \"orphans\": [],\n  \"searchUnread\": 0,\n  \"completeness\": {\n",
    "    \"complete\": true,\n    \"reasons\": []\n  },\n  \"indexState\": [\n    {\n",
    "      \"folder\": \"/repo\",\n      \"revision\": \"a1\",\n      \"writes\": 3\n    }\n  ],\n",
    "  \"staleFiles\": [\n    \"src/a.rs\"\n  ]\n}\n--- exit 0 ---\n",
);
// Impact JSON as tools print it (serde_json pretty, 2-space indent): entries with `uncertainPath`, one
// edge marked with `confidence` and `nameOnly` after its own `metadata.confidence`, then `completeness`,
// `indexState` and `staleFiles`.
const IMPACT_JSON_TESSERA: &str = concat!(
    "{\n  \"symbol\": \"r\",\n  \"depth\": 2,\n  \"definitions\": [\n    {\n",
    "      \"affected\": [\n        {\n          \"id\": \"c\",\n          \"name\": \"c\",\n",
    "          \"filePath\": \"b.rs\",\n          \"startLine\": 4,\n",
    "          \"uncertainPath\": true\n        }\n      ],\n      \"edges\": [\n        {\n",
    "          \"source\": \"c\",\n          \"target\": \"r\",\n          \"metadata\": {\n",
    "            \"confidence\": 0.9,\n            \"resolvedBy\": \"exact-match\"\n          },\n",
    "          \"provenance\": null,\n          \"confidence\": 0.9,\n",
    "          \"nameOnly\": true\n        },\n        {\n          \"source\": \"d\",\n",
    "          \"target\": \"r\",\n          \"provenance\": null\n        }\n      ]\n    }\n",
    "  ],\n  \"affected\": [\n    {\n      \"name\": \"c\",\n      \"filePath\": \"b.rs\",\n",
    "      \"startLine\": 4,\n      \"uncertainPath\": false\n    }\n  ],\n  \"completeness\": {\n",
    "    \"complete\": false,\n    \"reasons\": [\n      {\n        \"kind\": \"stale\",\n",
    "        \"detail\": \"1 file changed on disk\"\n      }\n    ]\n  },\n  \"indexState\": [\n",
    "    {\n      \"folder\": \"/repo\",\n      \"revision\": \"a1\",\n      \"writes\": 3\n",
    "    }\n  ],\n  \"staleFiles\": [\n    \"b.rs\"\n  ]\n}\n--- exit 0 ---\n",
);
// The same answer as the fork prints it.
const IMPACT_JSON_FORK: &str = concat!(
    "{\n  \"symbol\": \"r\",\n  \"depth\": 2,\n  \"definitions\": [\n    {\n",
    "      \"affected\": [\n        {\n          \"id\": \"c\",\n          \"name\": \"c\",\n",
    "          \"filePath\": \"b.rs\",\n          \"startLine\": 4\n        }\n      ],\n",
    "      \"edges\": [\n        {\n          \"source\": \"c\",\n          \"target\": \"r\",\n",
    "          \"metadata\": {\n            \"confidence\": 0.9,\n",
    "            \"resolvedBy\": \"exact-match\"\n          },\n          \"provenance\": null\n",
    "        },\n        {\n          \"source\": \"d\",\n          \"target\": \"r\",\n",
    "          \"provenance\": null\n        }\n      ]\n    }\n  ],\n  \"affected\": [\n    {\n",
    "      \"name\": \"c\",\n      \"filePath\": \"b.rs\",\n      \"startLine\": 4\n    }\n  ]\n",
    "}\n--- exit 0 ---\n",
);
// A read the index kept changing under: only `completeness` and `indexState`.
const UNSETTLED_JSON_TESSERA: &str = concat!(
    "{\n  \"completeness\": {\n    \"complete\": false,\n    \"reasons\": []\n  },\n",
    "  \"indexState\": []\n}\n",
);
// An unsettled `-j` read as tool-support's unsettled_json prints it.
const UNSETTLED_JSON_REAL: &str = concat!(
    "{\n  \"completeness\": {\n    \"complete\": false,\n    \"reasons\": [\n      {\n",
    "        \"kind\": \"cutShort\",\n",
    "        \"detail\": \"cut short by the index changing during all 3 reads\"\n      }\n    ]\n  },\n",
    "  \"indexState\": [\n    {\n      \"folder\": \"/repo\",\n      \"revision\": \"a1\",\n",
    "      \"writes\": 3\n    }\n  ]\n}\n--- exit 0 ---\n",
);
// `completeness` as the first key, another key after it.
const FIRST_KEY_JSON_TESSERA: &str = concat!(
    "{\n  \"completeness\": {\n    \"complete\": true,\n    \"reasons\": []\n  },\n",
    "  \"added\": 1\n}\n",
);

fn zut_output_text_strips_map_tesseras_output_text_to_the_forks() {
    let cases = [
        (
            "state several layers",
            "answer\n\nIndex: top write 3\nIndex: base write 7",
            "answer\n",
        ),
        ("state no revision", "answer\n\nIndex: no revision write 0", "answer\n"),
        (
            "state several stale files",
            "answer\n\nStale: src/a.rs\nStale: src/b.rs\nIndex: abc123 write 4",
            "answer\n",
        ),
        (
            "callers complete stale state",
            "**Callers of dispatch (1 found)**\n\n- main (function) - src/main.rs:44\n\nComplete.\nStale: src/a.rs\nStale: src/b.rs\nIndex: abc123 write 4\n--- exit 0 ---\n",
            "**Callers of dispatch (1 found)**\n\n- main (function) - src/main.rs:44\n--- exit 0 ---\n",
        ),
        ("orphans complete stale state", ORPHANS_STATE, ORPHANS_FORK),
        (
            "state before stderr",
            "answer\n\nStale: src/a.rs\nIndex: a1 write 3\n--- stderr ---\ncheckpoint\n--- exit 0 ---\n",
            "answer\n--- stderr ---\ncheckpoint\n--- exit 0 ---\n",
        ),
        (
            "state without completeness",
            "answer\n\nIndex: abc123 write 4\n--- exit 0 ---\n",
            "answer\n--- exit 0 ---\n",
        ),
        (
            "state before the checkpoint footer",
            "answer\n\nIndex: a1 write 3\n\nCheckpoint: head=none dirty=none pending=1 fresh=no\nNote: the index did not catch up within the time bound; 1 file is pending, and this answer may not reflect them.\n--- exit 0 ---\n",
            "answer\n\nCheckpoint: head=none dirty=none pending=1 fresh=no\nNote: the index did not catch up within the time bound; 1 file is pending, and this answer may not reflect them.\n--- exit 0 ---\n",
        ),
        // The CLI graph forms print the fork's body, blank line after the last group kept, then the state
        // block: the block goes and the blank stays.
        (
            "cli callers complete",
            "method      insertEntry (calls itself)\n  packages/a/FedOutboxStore.swift:328\n\nComplete.\nIndex: 4e07 write 1\n--- exit 0 ---\n",
            "method      insertEntry (calls itself)\n  packages/a/FedOutboxStore.swift:328\n\n--- exit 0 ---\n",
        ),
        (
            "cli callers may be missing",
            "function    main\n  apps/mootx01/rust/src/main.rs:44\n\nMay be missing edges: 15 unresolved references named dispatch\nIndex: 4e07 write 1\n--- exit 0 ---\n",
            "function    main\n  apps/mootx01/rust/src/main.rs:44\n\n--- exit 0 ---\n",
        ),
        (
            "cli callees index only",
            "method      insert\n  apps/a/SensitivityFilteredStorage.swift:284\n\nIndex: 4e07 write 1\n--- exit 0 ---\n",
            "method      insert\n  apps/a/SensitivityFilteredStorage.swift:284\n\n--- exit 0 ---\n",
        ),
        (
            "cli implementations",
            "  struct    ThrowingFloatProvider  implements  packages/a/sub_span_scoring_tests.rs:91  [test]\n\nIndex: 4e07 write 1\n--- exit 0 ---\n",
            "  struct    ThrowingFloatProvider  implements  packages/a/sub_span_scoring_tests.rs:91  [test]\n\n--- exit 0 ---\n",
        ),
        (
            "cli impact last entry marked",
            "examples/a/ContentView.swift\n  property    body:23 [reached only through uncertain edges]\n\nMay be missing edges: 7 edges bound by name only\nIndex: 4e07 write 1\n--- exit 0 ---\n",
            "examples/a/ContentView.swift\n  property    body:23\n\n--- exit 0 ---\n",
        ),
        (
            "cli grep",
            "  L338: private static func insertEntry(\n\nIndex: a1 write 3\n--- exit 0 ---\n",
            "  L338: private static func insertEntry(\n--- exit 0 ---\n",
        ),
        (
            "quoted source before the state block",
            "**node**\n\n  12\tlet x = 1;\n\nIndex: a1 write 3\n--- exit 0 ---\n",
            "**node**\n\n  12\tlet x = 1;\n--- exit 0 ---\n",
        ),
        (
            "deeper indented line before the state block",
            "    chunks  a.swift:447  index  exact-match 0.9\n\nIndex: a1 write 3\n--- exit 0 ---\n",
            "    chunks  a.swift:447  index  exact-match 0.9\n--- exit 0 ---\n",
        ),
        // MCP grep and search bodies end in their own newline before the state block's two.
        (
            "mcp grep",
            "dispatch · function · src/recipe_tools.rs:L514-L558 · 1 in-edges\n  L514: pub fn dispatch(\n\n\nIndex: 4e07 write 1\n--- exit 0 ---\n",
            "dispatch · function · src/recipe_tools.rs:L514-L558 · 1 in-edges\n  L514: pub fn dispatch(\n--- exit 0 ---\n",
        ),
        (
            "mcp search",
            "**loadBandit** (method)\npackages/a/CoRecallCountsTests.swift:37\n\n\nIndex: 4e07 write 1\n--- exit 0 ---\n",
            "**loadBandit** (method)\npackages/a/CoRecallCountsTests.swift:37\n--- exit 0 ---\n",
        ),
        (
            "mcp search before the checkpoint footer",
            "**loadBandit** (method)\npackages/a/CoRecallCountsTests.swift:37\n\n\nIndex: 4e07 write 1\n\nCheckpoint: head=4e07 dirty=none pending=0 fresh=yes\n--- exit 0 ---\n",
            "**loadBandit** (method)\npackages/a/CoRecallCountsTests.swift:37\n\n\nCheckpoint: head=4e07 dirty=none pending=0 fresh=yes\n--- exit 0 ---\n",
        ),
        (
            "mcp callers complete before the checkpoint footer",
            "- insertEntry (method) - a.swift:328 — calls itself\n\nComplete.\nIndex: 4e07 write 1\n\nCheckpoint: head=4e07 dirty=none pending=0 fresh=yes\n--- exit 0 ---\n",
            "- insertEntry (method) - a.swift:328 — calls itself\n\nCheckpoint: head=4e07 dirty=none pending=0 fresh=yes\n--- exit 0 ---\n",
        ),
        (
            "stale in docstring stays",
            "**node**\n\nStale: x\nsource continues\n\nStale: src/a.rs\nIndex: a1 write 3\n--- exit 0 ---\n",
            "**node**\n\nStale: x\nsource continues\n--- exit 0 ---\n",
        ),
        (
            "fork status index stays",
            "status\n\nIndex: <RUN>/repo/.codegraph/codegraph.db\n--- exit 0 ---\n",
            "status\n\nIndex: <RUN>/repo/.codegraph/codegraph.db\n--- exit 0 ---\n",
        ),
        (
            "unsettled read",
            "May be missing edges: cut short by the index changing during all 3 reads\nIndex: top write 3\nIndex: base write 7",
            "",
        ),
        (
            "unsettled orphans read",
            "May be missing edges: cut short by the index changing during all 3 reads\nIndex: no revision write 0\n--- exit 0 ---\n",
            "--- exit 0 ---\n",
        ),
        (
            "unsettled read before the checkpoint footer",
            "May be missing edges: cut short by the index changing during all 3 reads\nIndex: a1 write 3\n\nCheckpoint: head=none dirty=none pending=0 fresh=yes\n--- exit 0 ---\n",
            "\n\nCheckpoint: head=none dirty=none pending=0 fresh=yes\n--- exit 0 ---\n",
        ),
        ("unsettled json", UNSETTLED_JSON_REAL, "{}\n--- exit 0 ---\n"),
        (
            "quoted index line in numbered source stays",
            "**node**\n\n  12\tIndex: x write 3\n--- exit 0 ---\n",
            "**node**\n\n  12\tIndex: x write 3\n--- exit 0 ---\n",
        ),
        // Every one-state read prints at least one `Index:` line (one per layer), and the answers
        // with none are refusals that quote no source, so a bare one at the foot is the block.
        (
            "index line ending an answer with no state block",
            "**node**\n\nIndex: x write 3\n--- exit 0 ---\n",
            "**node**\n--- exit 0 ---\n",
        ),
        (
            "stale without index stays",
            "answer\n\nStale: x\nStale: y\n--- exit 0 ---\n",
            "answer\n\nStale: x\nStale: y\n--- exit 0 ---\n",
        ),
        (
            "callers complete",
            "**Callers of dispatch (1 found)**\n\n- main (function) - src/main.rs:44\n\nComplete.\n--- exit 0 ---\n",
            "**Callers of dispatch (1 found)**\n\n- main (function) - src/main.rs:44\n--- exit 0 ---\n",
        ),
        (
            "callers may be missing",
            "**Callers of dispatch (1 found)**\n\n- main (function) - src/main.rs:44\n\nMay be missing edges: 3 unresolved references named parse; cut short by the limit of 20\n--- exit 0 ---\n",
            "**Callers of dispatch (1 found)**\n\n- main (function) - src/main.rs:44\n--- exit 0 ---\n",
        ),
        ("orphans text", ORPHANS_TESSERA, ORPHANS_FORK),
        ("orphans json", ORPHANS_JSON_TESSERA, ORPHANS_JSON_FORK),
        (
            "callers empty",
            "No callers found in the index for \"parse\"\n\nComplete.\n--- exit 0 ---\n",
            "No callers found for \"parse\"\n--- exit 0 ---\n",
        ),
        (
            "callers empty section",
            "**Callers of run — 2 distinct definitions (narrow with `file`)**\n\n### src/a.rs:1\n- (no callers found in the index)\n\nComplete.\n",
            "**Callers of run — 2 distinct definitions (narrow with `file`)**\n\n### src/a.rs:1\n- (no callers)\n",
        ),
        (
            "impact empty",
            "No impact found in the index for \"Q::run(\"a\") (src/a.rs:12)\"\n\nComplete.\n--- exit 0 ---\n",
            "**Impact: \"Q::run(\"a\") (src/a.rs:12)\" affects 0 symbols**\n--- exit 0 ---\n",
        ),
        (
            "explore marks",
            "- a → b [name only]\n- c → d [low confidence 0.42]\n- e → f [name only] [low confidence 0.5]\n",
            "- a → b\n- c → d\n- e → f\n",
        ),
        ("unmarked relationship", "- a → b\n", "- a → b\n"),
        ("brackets in a name", "- a → operator[]\n", "- a → operator[]\n"),
        ("mark text inside a name", "- a → arr[name only]\n", "- a → arr[name only]\n"),
        (
            "impact one marked entry",
            "**src/a.rs:**\nreenroll:648 [reached only through uncertain edges]\n",
            "**src/a.rs:**\nreenroll:648\n",
        ),
        (
            "impact entries some marked",
            "run:15 [reached only through uncertain edges], run:128, load:111 [reached only through uncertain edges]\n",
            "run:15, run:128, load:111\n",
        ),
        (
            "cli impact marked entry",
            "  method      reenroll:648 [reached only through uncertain edges]\n",
            "  method      reenroll:648\n",
        ),
        (
            "cli impact file group",
            "packages/a/VectorStore.swift\n  method      _ensureIndexBuilt:1958 [reached only through uncertain edges]\n  method      addPayload:551 [reached only through uncertain edges]\n  method      run:128\n",
            "packages/a/VectorStore.swift\n  method      _ensureIndexBuilt:1958\n  method      addPayload:551\n  method      run:128\n",
        ),
        (
            "quoted source holding a cli impact entry and its mark",
            "  12\t  method      reenroll:648 [reached only through uncertain edges]\n",
            "  12\t  method      reenroll:648 [reached only through uncertain edges]\n",
        ),
        ("impact name with brackets", "operator[]:12, a:3\n", "operator[]:12, a:3\n"),
        (
            "impact marked name with brackets",
            "operator[]:12 [reached only through uncertain edges]\n",
            "operator[]:12\n",
        ),
        (
            "flow marks",
            "   ↓ calls [name only]\n   ↓ calls (when x > 0) [low confidence 0.42]\n   ↓ calls [name only] [low confidence 0.5]\n",
            "   ↓ calls\n   ↓ calls (when x > 0)\n   ↓ calls\n",
        ),
        ("unmarked flow line", "   ↓ calls (when a[0])\n", "   ↓ calls (when a[0])\n"),
        ("flow kind with brackets", "   ↓ calls[x] y\n", "   ↓ calls[x] y\n"),
        ("completeness word not alone", "x\nComplete. Done\n", "x\nComplete. Done\n"),
        ("quoted source", "  12\tlet x = \"[name only]\";\n", "  12\tlet x = \"[name only]\";\n"),
        (
            "quoted source holding an impact entry and its mark",
            "  12\tlet m = \"a, x:3 [reached only through uncertain edges]\";\n",
            "  12\tlet m = \"a, x:3 [reached only through uncertain edges]\";\n",
        ),
        (
            "impact mark not after a name:line entry",
            "note: a, b [reached only through uncertain edges]\n",
            "note: a, b [reached only through uncertain edges]\n",
        ),
        ("orphans json with index state", ORPHANS_JSON_STATE, ORPHANS_JSON_FORK),
        ("impact json", IMPACT_JSON_TESSERA, IMPACT_JSON_FORK),
        ("fork-shaped impact json", IMPACT_JSON_FORK, IMPACT_JSON_FORK),
        ("json of only stripped keys", UNSETTLED_JSON_TESSERA, "{}\n"),
        ("json whose first key is stripped", FIRST_KEY_JSON_TESSERA, "{\n  \"added\": 1\n}\n"),
        ("fork-shaped orphans", ORPHANS_FORK, ORPHANS_FORK),
        ("fork-shaped json", ORPHANS_JSON_FORK, ORPHANS_JSON_FORK),
    ];
    let strips = output_text_strips();
    let mut failures = Vec::new();
    for (name, input, expected) in cases {
        let got = normalise_text(input, &strips);
        let again = normalise_text(&got, &strips);
        if got != expected || again != got {
            failures.push((name, got, again));
        }
    }
    assert_eq!(failures, vec![]);
}

case_table! {
    zut_output_text_strips_map_tesseras_output_text_to_the_forks,
}
